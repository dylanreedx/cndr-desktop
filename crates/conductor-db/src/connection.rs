use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::UNIX_EPOCH;

use dashmap::DashMap;
use parking_lot::Mutex;
use rusqlite::{Connection, OpenFlags};

use conductor_core::DatabaseConnection;
use crate::error::{DbError, DbResult};
use crate::schema::{FeatureTableColumns, MemoryTableColumns, SchemaVersion, detect_feature_columns, detect_memory_columns, detect_schema_version, is_valid_conductor_db};

pub struct DbConnection {
    conn: Mutex<Connection>,
    pub path: String,
    pub alias: String,
    mtime: AtomicI64,
    pub project_count: i64,
    pub is_valid: bool,
    pub schema_version: SchemaVersion,
    pub feature_columns: FeatureTableColumns,
    pub memory_columns: MemoryTableColumns,
}

impl DbConnection {
    pub fn with_conn<F, T>(&self, f: F) -> DbResult<T>
    where
        F: FnOnce(&Connection) -> DbResult<T>,
    {
        let guard = self.conn.lock();
        f(&guard)
    }

    pub fn mtime(&self) -> i64 {
        self.mtime.load(Ordering::Relaxed)
    }

    pub fn to_meta(&self) -> DatabaseConnection {
        DatabaseConnection {
            path: self.path.clone(),
            alias: self.alias.clone(),
            mtime: self.mtime(),
            project_count: self.project_count,
            is_valid: self.is_valid,
        }
    }
}

impl std::fmt::Debug for DbConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DbConnection")
            .field("path", &self.path)
            .field("alias", &self.alias)
            .field("schema_version", &self.schema_version)
            .finish_non_exhaustive()
    }
}

pub struct ConnectionPool {
    inner: DashMap<String, Arc<DbConnection>>,
}

impl ConnectionPool {
    pub fn new() -> Self {
        Self {
            inner: DashMap::new(),
        }
    }

    pub fn open_database(&self, path: impl AsRef<Path>) -> DbResult<Arc<DbConnection>> {
        let path_ref = path.as_ref();
        let canonical = std::fs::canonicalize(path_ref)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path_ref.to_string_lossy().to_string());

        // Return existing if already open
        if let Some(existing) = self.inner.get(&canonical) {
            return Ok(Arc::clone(existing.value()));
        }

        // Check file exists
        if !path_ref.exists() {
            return Err(DbError::NotFound { path: canonical });
        }

        // Open read-only
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_URI;
        let conn = Connection::open_with_flags(path_ref, flags)?;

        // Validate
        let is_valid = is_valid_conductor_db(&conn)?;

        let (schema_version, project_count, feature_columns, memory_columns) = if is_valid {
            let sv = detect_schema_version(&conn)?;
            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;
            let fc = detect_feature_columns(&conn);
            let mc = detect_memory_columns(&conn);
            (sv, count, fc, mc)
        } else {
            (SchemaVersion::V1, 0, FeatureTableColumns::default(), MemoryTableColumns::default())
        };

        // Get mtime
        let mtime = std::fs::metadata(path_ref)
            .and_then(|m| m.modified())
            .map(|t| {
                t.duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0)
            })
            .unwrap_or(0);

        let alias = derive_unique_alias(path_ref, &canonical, &self.inner);

        let db_conn = Arc::new(DbConnection {
            conn: Mutex::new(conn),
            path: canonical.clone(),
            alias,
            mtime: AtomicI64::new(mtime),
            project_count,
            is_valid,
            schema_version,
            feature_columns,
            memory_columns,
        });

        self.inner.insert(canonical, Arc::clone(&db_conn));
        Ok(db_conn)
    }

    pub fn close_database(&self, path: impl AsRef<Path>) {
        let canonical = std::fs::canonicalize(path.as_ref())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.as_ref().to_string_lossy().to_string());
        self.inner.remove(&canonical);
    }

    pub fn close_all(&self) {
        self.inner.clear();
    }

    pub fn get_database(&self, alias_or_path: &str) -> Option<Arc<DbConnection>> {
        // Direct key lookup
        if let Some(entry) = self.inner.get(alias_or_path) {
            return Some(Arc::clone(entry.value()));
        }
        // Canonicalize and try
        if let Ok(canonical) = std::fs::canonicalize(alias_or_path) {
            let key = canonical.to_string_lossy().to_string();
            if let Some(entry) = self.inner.get(&key) {
                return Some(Arc::clone(entry.value()));
            }
        }
        // Alias scan
        for entry in self.inner.iter() {
            if entry.value().alias == alias_or_path {
                return Some(Arc::clone(entry.value()));
            }
        }
        None
    }

    pub fn get_active_databases(&self) -> Vec<Arc<DbConnection>> {
        self.inner
            .iter()
            .filter(|e| e.value().is_valid)
            .map(|e| Arc::clone(e.value()))
            .collect()
    }

    pub fn get_databases_meta(&self) -> Vec<DatabaseConnection> {
        self.inner
            .iter()
            .filter(|e| e.value().is_valid)
            .map(|e| e.value().to_meta())
            .collect()
    }

    pub fn update_mtime(&self, path: impl AsRef<Path>) -> i64 {
        let canonical = std::fs::canonicalize(path.as_ref())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.as_ref().to_string_lossy().to_string());
        if let Some(entry) = self.inner.get(&canonical) {
            let mtime = std::fs::metadata(path.as_ref())
                .and_then(|m| m.modified())
                .map(|t| {
                    t.duration_since(UNIX_EPOCH)
                        .map(|d| d.as_millis() as i64)
                        .unwrap_or(0)
                })
                .unwrap_or(0);
            entry.value().mtime.store(mtime, Ordering::Relaxed);
            mtime
        } else {
            0
        }
    }

    pub fn check_mtime_changed(&self, path: impl AsRef<Path>) -> bool {
        let canonical = std::fs::canonicalize(path.as_ref())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.as_ref().to_string_lossy().to_string());
        if let Some(entry) = self.inner.get(&canonical) {
            let current = std::fs::metadata(path.as_ref())
                .and_then(|m| m.modified())
                .map(|t| {
                    t.duration_since(UNIX_EPOCH)
                        .map(|d| d.as_millis() as i64)
                        .unwrap_or(0)
                })
                .unwrap_or(0);
            current > entry.value().mtime()
        } else {
            false
        }
    }

    pub fn connection_count(&self) -> usize {
        self.inner.len()
    }
}

impl Default for ConnectionPool {
    fn default() -> Self {
        Self::new()
    }
}

// --- Write connection ---

pub fn run_with_write_connection<F, T>(path: impl AsRef<Path>, f: F) -> DbResult<T>
where
    F: FnOnce(&Connection) -> DbResult<T>,
{
    let path_ref = path.as_ref();
    if !path_ref.exists() {
        return Err(DbError::NotFound {
            path: path_ref.to_string_lossy().to_string(),
        });
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path_ref, flags)?;
    f(&conn)
}

// --- Alias derivation ---

pub fn derive_alias(path: impl AsRef<Path>) -> String {
    let path_str = path.as_ref().to_string_lossy();
    let parts: Vec<&str> = path_str.split('/').filter(|s| !s.is_empty()).collect();
    if let Some(idx) = parts.iter().position(|&s| s == ".conductor")
        && idx > 0
    {
        return parts[idx - 1].to_string();
    }
    "root".to_string()
}

pub(crate) fn derive_unique_alias(
    path: impl AsRef<Path>,
    canonical_key: &str,
    pool: &DashMap<String, Arc<DbConnection>>,
) -> String {
    let base = derive_alias(path.as_ref());
    let has_collision = pool.iter().any(|entry| {
        entry.value().alias == base && entry.key() != canonical_key
    });
    if !has_collision {
        return base;
    }

    let path_str = path.as_ref().to_string_lossy();
    let parts: Vec<&str> = path_str.split('/').filter(|s| !s.is_empty()).collect();
    if let Some(idx) = parts.iter().position(|&s| s == ".conductor")
        && idx >= 2
    {
        return format!("{}/{}", parts[idx - 2], base);
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use tempfile::NamedTempFile;

    // --- derive_alias ---

    #[test]
    fn derive_alias_standard_conductor_path() {
        let path = "/home/user/my-project/.conductor/conductor.db";
        assert_eq!(derive_alias(path), "my-project");
    }

    #[test]
    fn derive_alias_nested_path() {
        let path = "/workspace/org/repo/.conductor/conductor.db";
        assert_eq!(derive_alias(path), "repo");
    }

    #[test]
    fn derive_alias_no_conductor_dir() {
        let path = "/home/user/some-file.db";
        assert_eq!(derive_alias(path), "root");
    }

    #[test]
    fn derive_alias_conductor_at_root() {
        // .conductor is at position 0 in parts (after filtering empty)
        let path = "/.conductor/conductor.db";
        assert_eq!(derive_alias(path), "root");
    }

    #[test]
    fn derive_alias_relative_like_path() {
        let path = "project/.conductor/conductor.db";
        assert_eq!(derive_alias(path), "project");
    }

    // --- Integration tests using in-memory SQLite ---

    fn create_v1_db_file() -> NamedTempFile {
        let f = NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch(
            "CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                project_type TEXT NOT NULL,
                workspace_path TEXT,
                depends_on TEXT,
                ready_threshold INTEGER NOT NULL DEFAULT 2,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE memories (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                name TEXT NOT NULL,
                content TEXT NOT NULL,
                importance INTEGER,
                created_at INTEGER NOT NULL
            );",
        )
        .unwrap();
        f
    }

    fn create_v2_db_file() -> NamedTempFile {
        let f = NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch(
            "CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                project_type TEXT NOT NULL,
                workspace_path TEXT,
                depends_on TEXT,
                ready_threshold INTEGER NOT NULL DEFAULT 2,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE memories (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                name TEXT NOT NULL,
                content TEXT NOT NULL,
                memory_type TEXT NOT NULL DEFAULT 'general',
                importance REAL NOT NULL DEFAULT 0.5,
                access_count INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                last_accessed_at INTEGER
            );
            CREATE TABLE memory_associations (
                id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                relation TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );",
        )
        .unwrap();
        f
    }

    fn create_invalid_db_file() -> NamedTempFile {
        let f = NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch("CREATE TABLE unrelated (id INTEGER PRIMARY KEY);")
            .unwrap();
        f
    }

    // --- Schema detection via ConnectionPool ---

    #[test]
    fn pool_open_v1_database() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        assert!(db.is_valid);
        assert_eq!(db.schema_version, SchemaVersion::V1);
        assert_eq!(db.project_count, 0);
    }

    #[test]
    fn pool_open_v2_database() {
        let db_file = create_v2_db_file();
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        assert!(db.is_valid);
        assert_eq!(db.schema_version, SchemaVersion::V2);
    }

    #[test]
    fn pool_open_invalid_database_is_not_valid() {
        let db_file = create_invalid_db_file();
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        assert!(!db.is_valid);
        assert_eq!(db.schema_version, SchemaVersion::V1); // default
    }

    #[test]
    fn pool_open_nonexistent_returns_error() {
        let pool = ConnectionPool::new();
        let result = pool.open_database("/nonexistent/path/db.sqlite");
        assert!(matches!(result, Err(DbError::NotFound { .. })));
    }

    #[test]
    fn pool_returns_same_arc_for_same_path() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        let db1 = pool.open_database(db_file.path()).unwrap();
        let db2 = pool.open_database(db_file.path()).unwrap();
        // Same Arc (same pointer)
        assert!(Arc::ptr_eq(&db1, &db2));
    }

    #[test]
    fn pool_connection_count() {
        let f1 = create_v1_db_file();
        let f2 = create_v2_db_file();
        let pool = ConnectionPool::new();
        assert_eq!(pool.connection_count(), 0);
        pool.open_database(f1.path()).unwrap();
        assert_eq!(pool.connection_count(), 1);
        pool.open_database(f2.path()).unwrap();
        assert_eq!(pool.connection_count(), 2);
    }

    #[test]
    fn pool_close_database() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        pool.open_database(db_file.path()).unwrap();
        assert_eq!(pool.connection_count(), 1);
        pool.close_database(db_file.path());
        assert_eq!(pool.connection_count(), 0);
    }

    #[test]
    fn pool_close_all() {
        let f1 = create_v1_db_file();
        let f2 = create_v2_db_file();
        let pool = ConnectionPool::new();
        pool.open_database(f1.path()).unwrap();
        pool.open_database(f2.path()).unwrap();
        pool.close_all();
        assert_eq!(pool.connection_count(), 0);
    }

    #[test]
    fn pool_get_active_databases_filters_invalid() {
        let valid_file = create_v1_db_file();
        let invalid_file = create_invalid_db_file();
        let pool = ConnectionPool::new();
        pool.open_database(valid_file.path()).unwrap();
        pool.open_database(invalid_file.path()).unwrap();
        assert_eq!(pool.connection_count(), 2);
        let active = pool.get_active_databases();
        assert_eq!(active.len(), 1);
        assert!(active[0].is_valid);
    }

    #[test]
    fn pool_get_databases_meta() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        pool.open_database(db_file.path()).unwrap();
        let meta = pool.get_databases_meta();
        assert_eq!(meta.len(), 1);
        assert!(meta[0].is_valid);
    }

    #[test]
    fn pool_get_database_by_alias() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        let alias = db.alias.clone();
        let found = pool.get_database(&alias);
        assert!(found.is_some());
        assert_eq!(found.unwrap().path, db.path);
    }

    #[test]
    fn pool_get_database_missing_returns_none() {
        let pool = ConnectionPool::new();
        assert!(pool.get_database("nonexistent-alias").is_none());
    }

    #[test]
    fn db_connection_to_meta() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        let meta = db.to_meta();
        assert_eq!(meta.path, db.path);
        assert_eq!(meta.alias, db.alias);
        assert_eq!(meta.is_valid, db.is_valid);
        assert_eq!(meta.project_count, db.project_count);
    }

    #[test]
    fn db_connection_with_conn_executes_query() {
        let db_file = create_v1_db_file();
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        let result = db.with_conn(|conn| {
            let count: i64 = conn
                .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))
                .map_err(crate::error::DbError::Sqlite)?;
            Ok(count)
        });
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn run_with_write_connection_nonexistent_returns_error() {
        let result = run_with_write_connection("/nonexistent/db.sqlite", |_conn| Ok(()));
        assert!(matches!(result, Err(DbError::NotFound { .. })));
    }

    #[test]
    fn run_with_write_connection_can_write() {
        let db_file = create_v1_db_file();
        let result = run_with_write_connection(db_file.path(), |conn| {
            conn.execute(
                "INSERT INTO projects (id, name, project_type, ready_threshold, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params!["p1", "Test", "rust", 2_i64, 1_700_000_000_i64],
            )
            .map_err(crate::error::DbError::Sqlite)?;
            Ok(())
        });
        assert!(result.is_ok());

        // Verify via read-only pool
        let pool = ConnectionPool::new();
        let db = pool.open_database(db_file.path()).unwrap();
        assert_eq!(db.project_count, 1);
    }
}
