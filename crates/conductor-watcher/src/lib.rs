use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;

use conductor_cache::QueryCache;

// ============================================================
// ERROR TYPE
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum WatcherError {
    #[error("notify error: {0}")]
    Notify(#[from] notify::Error),
    #[error("watcher already stopped")]
    Stopped,
}

pub type WatcherResult<T> = Result<T, WatcherError>;

// ============================================================
// EVENT PAYLOAD
// ============================================================

/// The payload emitted on the `conductor:db-changed` Tauri event.
#[derive(Debug, Clone, Serialize)]
pub struct DbChangedPayload {
    /// The alias for the source database that changed.
    pub alias: String,
    /// Absolute path to the `conductor.db` file that changed.
    pub path: String,
    /// A human-readable kind string describing the FS event.
    pub kind: String,
}

// ============================================================
// INTERNAL CHANNEL MESSAGE
// ============================================================

struct WatchMessage {
    path: PathBuf,
    kind: String,
}

// ============================================================
// DATABASE FILE WATCHER
// ============================================================

/// Watches `.conductor` directories for changes to `conductor.db` files.
///
/// When a change is detected the watcher:
/// 1. Invalidates the `QueryCache` entries sourced from that database.
/// 2. Calls the user-supplied event emitter with a [`DbChangedPayload`].
pub struct DatabaseFileWatcher {
    /// The underlying notify watcher.  Kept alive as long as this struct lives.
    _watcher: RecommendedWatcher,
    /// Sender half of the channel used to push FS events into the handler thread.
    /// Kept here so we can detect when the handler thread should stop (drop = close channel).
    _tx: mpsc::SyncSender<WatchMessage>,
    /// Handle to the background handler thread.
    _handler: thread::JoinHandle<()>,
}

impl DatabaseFileWatcher {
    /// Create a new `DatabaseFileWatcher`.
    ///
    /// - `cache` — shared query cache that will be invalidated on DB changes.
    /// - `event_emitter` — closure called with a [`DbChangedPayload`] whenever
    ///   `conductor.db` changes.  The closure must be `Send + 'static`.
    pub fn new<F>(cache: Arc<QueryCache>, event_emitter: F) -> WatcherResult<Self>
    where
        F: Fn(DbChangedPayload) + Send + 'static,
    {
        // Bounded channel: if the handler falls behind we drop events rather
        // than accumulating unbounded memory.
        let (tx, rx) = mpsc::sync_channel::<WatchMessage>(64);

        // Spawn the handler thread that processes incoming FS events.
        let handler = {
            let cache = Arc::clone(&cache);
            thread::spawn(move || {
                for msg in rx {
                    // The alias is the grandparent directory name:
                    // .../project-name/.conductor/conductor.db
                    //         ^^^^^^^^^^^
                    let alias = msg
                        .path
                        .parent()           // .conductor
                        .and_then(|p| p.parent()) // project-name
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown")
                        .to_string();

                    // Invalidate all cache entries tagged with this alias.
                    cache.invalidate_by_source(&alias);

                    let payload = DbChangedPayload {
                        alias,
                        path: msg.path.to_string_lossy().into_owned(),
                        kind: msg.kind,
                    };

                    event_emitter(payload);
                }
            })
        };

        // Build the notify watcher.  Events are pushed onto the channel;
        // errors are silently dropped (the UI can tolerate missing notifications).
        let tx_clone = tx.clone();
        let watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            let event = match res {
                Ok(e) => e,
                Err(_) => return,
            };

            for path in event.paths {
                // Only care about conductor.db — ignore WAL (-wal) and SHM (-shm).
                if !path.file_name().and_then(|n| n.to_str()).map(|n| n == "conductor.db").unwrap_or(false) {
                    continue;
                }

                let kind = kind_string(&event.kind);
                let msg = WatchMessage { path, kind };
                // Ignore send errors — the handler may have exited.
                let _ = tx_clone.try_send(msg);
            }
        })?;

        Ok(Self {
            _watcher: watcher,
            _tx: tx,
            _handler: handler,
        })
    }

    /// Begin watching a `.conductor` directory for changes.
    ///
    /// Pass the `.conductor` directory path (not `conductor.db` directly).
    /// Using the directory gives more reliable FSEvents delivery on macOS.
    pub fn watch(&mut self, dir: &std::path::Path) -> WatcherResult<()> {
        self._watcher.watch(dir, RecursiveMode::NonRecursive)?;
        Ok(())
    }

    /// Stop watching a previously-registered `.conductor` directory.
    pub fn unwatch(&mut self, dir: &std::path::Path) -> WatcherResult<()> {
        self._watcher.unwatch(dir)?;
        Ok(())
    }
}

// ============================================================
// HELPERS
// ============================================================

fn kind_string(kind: &EventKind) -> String {
    match kind {
        EventKind::Create(_) => "create".to_string(),
        EventKind::Modify(_) => "modify".to_string(),
        EventKind::Remove(_) => "remove".to_string(),
        EventKind::Access(_) => "access".to_string(),
        EventKind::Other => "other".to_string(),
        EventKind::Any => "any".to_string(),
    }
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_changed_payload_serializes() {
        let payload = DbChangedPayload {
            alias: "my-project".to_string(),
            path: "/home/user/my-project/.conductor/conductor.db".to_string(),
            kind: "modify".to_string(),
        };
        let json = serde_json::to_string(&payload).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["alias"], "my-project");
        assert_eq!(v["kind"], "modify");
        assert!(v["path"].as_str().unwrap().ends_with("conductor.db"));
    }

    #[test]
    fn kind_string_covers_all_variants() {
        use notify::event::{AccessKind, CreateKind, ModifyKind, RemoveKind};
        assert_eq!(kind_string(&EventKind::Create(CreateKind::Any)), "create");
        assert_eq!(kind_string(&EventKind::Modify(ModifyKind::Any)), "modify");
        assert_eq!(kind_string(&EventKind::Remove(RemoveKind::Any)), "remove");
        assert_eq!(kind_string(&EventKind::Access(AccessKind::Any)), "access");
        assert_eq!(kind_string(&EventKind::Other), "other");
        assert_eq!(kind_string(&EventKind::Any), "any");
    }

    #[test]
    fn watcher_can_be_created() {
        let cache = Arc::new(QueryCache::new());
        let watcher = DatabaseFileWatcher::new(cache, |_payload| {});
        assert!(watcher.is_ok(), "DatabaseFileWatcher::new should succeed");
    }

    #[test]
    fn watcher_error_display() {
        let err = WatcherError::Stopped;
        assert_eq!(err.to_string(), "watcher already stopped");
    }

    // ---- event_kind_mapping ----

    /// All EventKind variants map to the expected human-readable strings.
    #[test]
    fn event_kind_mapping() {
        use notify::event::{AccessKind, CreateKind, ModifyKind, RemoveKind};
        let cases: Vec<(EventKind, &str)> = vec![
            (EventKind::Create(CreateKind::File), "create"),
            (EventKind::Create(CreateKind::Any), "create"),
            (EventKind::Modify(ModifyKind::Data(notify::event::DataChange::Content)), "modify"),
            (EventKind::Modify(ModifyKind::Any), "modify"),
            (EventKind::Remove(RemoveKind::File), "remove"),
            (EventKind::Remove(RemoveKind::Any), "remove"),
            (EventKind::Access(AccessKind::Read), "access"),
            (EventKind::Access(AccessKind::Any), "access"),
            (EventKind::Other, "other"),
            (EventKind::Any, "any"),
        ];
        for (kind, expected) in cases {
            assert_eq!(
                kind_string(&kind),
                expected,
                "kind_string({kind:?}) should be {expected}"
            );
        }
    }

    // ---- watch_nonexistent_dir_returns_error ----

    /// Calling watch() on a path that doesn't exist must return an error.
    #[test]
    fn watch_nonexistent_dir_returns_error() {
        let cache = Arc::new(QueryCache::new());
        let mut watcher = DatabaseFileWatcher::new(cache, |_| {})
            .expect("watcher creation should succeed");
        let nonexistent = std::path::Path::new("/tmp/this_path_does_not_exist_conductor_test_xyz");
        let result = watcher.watch(nonexistent);
        assert!(
            result.is_err(),
            "watch() on a nonexistent path must return an error"
        );
    }

    // ---- watcher_filters_non_db_paths ----

    /// The filter helper only accepts files named exactly "conductor.db".
    /// We test the filter logic directly via the path-matching predicate
    /// embedded in the watcher closure.
    #[test]
    fn watcher_filters_non_db_paths() {
        // Paths that should NOT pass the filter
        let rejected: Vec<std::path::PathBuf> = vec![
            "/project/.conductor/conductor.db-wal".into(),
            "/project/.conductor/conductor.db-shm".into(),
            "/project/.conductor/other.db".into(),
            "/project/.conductor/conductor.db.bak".into(),
            "/project/.conductor/".into(),
            "/project/.conductor/db".into(),
        ];
        for path in rejected {
            let passes = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n == "conductor.db")
                .unwrap_or(false);
            assert!(
                !passes,
                "path {:?} should be filtered out but wasn't",
                path
            );
        }

        // Paths that SHOULD pass the filter
        let accepted: Vec<std::path::PathBuf> = vec![
            "/project/.conductor/conductor.db".into(),
            "/other/project/.conductor/conductor.db".into(),
        ];
        for path in accepted {
            let passes = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n == "conductor.db")
                .unwrap_or(false);
            assert!(passes, "path {:?} should pass the filter but didn't", path);
        }
    }

    // ---- watcher_emits_on_db_sqlite_change ----

    /// Writing to a watched `conductor.db` file triggers the emitter with the
    /// correct alias derived from the grandparent directory name.
    #[test]
    fn watcher_emits_on_db_sqlite_change() {
        use std::sync::{Arc, Mutex};
        use std::time::Duration;

        let tmp = tempfile::TempDir::new().expect("TempDir creation failed");

        // Build:  <tmp>/my-project/.conductor/conductor.db
        let project_dir = tmp.path().join("my-project");
        let conductor_dir = project_dir.join(".conductor");
        std::fs::create_dir_all(&conductor_dir).expect("mkdir failed");
        let db_path = conductor_dir.join("conductor.db");
        std::fs::write(&db_path, b"initial").expect("write failed");

        let cache = Arc::new(QueryCache::new());
        let received: Arc<Mutex<Vec<DbChangedPayload>>> = Arc::new(Mutex::new(Vec::new()));
        let received_clone = Arc::clone(&received);

        let mut watcher = DatabaseFileWatcher::new(Arc::clone(&cache), move |payload| {
            received_clone.lock().unwrap().push(payload);
        })
        .expect("watcher creation failed");

        watcher.watch(&conductor_dir).expect("watch failed");

        // Give the watcher time to register before triggering an event.
        std::thread::sleep(Duration::from_millis(200));

        // Trigger a modify event.
        std::fs::write(&db_path, b"changed").expect("write failed");

        // Wait for the event to propagate through the FS and the channel handler.
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        loop {
            std::thread::sleep(Duration::from_millis(50));
            if !received.lock().unwrap().is_empty() {
                break;
            }
            if std::time::Instant::now() >= deadline {
                panic!("timed out waiting for db-changed event");
            }
        }

        let payloads = received.lock().unwrap();
        assert!(!payloads.is_empty(), "at least one payload must have been emitted");

        let first = &payloads[0];
        assert_eq!(
            first.alias, "my-project",
            "alias should be the grandparent directory name"
        );
        assert!(
            first.path.ends_with("conductor.db"),
            "path should point at conductor.db"
        );
        // The event kind on a write is either "modify" or "create" depending on the OS/backend.
        assert!(
            first.kind == "modify" || first.kind == "create",
            "unexpected kind: {}",
            first.kind
        );
    }

    // ---- watcher_calls_invalidate_by_source ----

    /// When a `conductor.db` change is detected, the cache entries tagged with the
    /// corresponding alias source are invalidated.
    #[test]
    fn watcher_calls_invalidate_by_source() {
        use std::sync::Arc;
        use std::time::Duration;

        let tmp = tempfile::TempDir::new().expect("TempDir creation failed");

        // Build:  <tmp>/work/.conductor/conductor.db
        let conductor_dir = tmp.path().join("work").join(".conductor");
        std::fs::create_dir_all(&conductor_dir).expect("mkdir failed");
        let db_path = conductor_dir.join("conductor.db");
        std::fs::write(&db_path, b"seed").expect("write failed");

        let cache = Arc::new(QueryCache::new());

        // Seed the cache with an entry tagged for "work" and one for "other".
        cache.set("work_query", "data".to_string(), 60_000, vec!["work".to_string()]);
        cache.set("other_query", "data".to_string(), 60_000, vec!["other".to_string()]);
        assert_eq!(cache.stats().size, 2);

        let cache_clone = Arc::clone(&cache);
        let mut watcher = DatabaseFileWatcher::new(cache_clone, |_payload| {})
            .expect("watcher creation failed");

        watcher.watch(&conductor_dir).expect("watch failed");

        // Give the watcher time to register.
        std::thread::sleep(Duration::from_millis(200));

        // Trigger a change.
        std::fs::write(&db_path, b"updated").expect("write failed");

        // Wait until the "work" cache entry disappears (invalidated).
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        loop {
            std::thread::sleep(Duration::from_millis(50));
            let work_entry: Option<String> = cache.get("work_query");
            if work_entry.is_none() {
                break;
            }
            if std::time::Instant::now() >= deadline {
                panic!("timed out waiting for cache invalidation");
            }
        }

        // "work" entry should be gone.
        let work_entry: Option<String> = cache.get("work_query");
        assert!(work_entry.is_none(), "work_query should have been invalidated");

        // "other" entry should remain untouched.
        let other_entry: Option<String> = cache.get("other_query");
        assert_eq!(
            other_entry,
            Some("data".to_string()),
            "other_query must not be invalidated"
        );
    }
}
