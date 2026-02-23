use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};

use conductor_cache::QueryCache;
use conductor_config::{ConfigManager, PartialSyncConfig};
use conductor_core::{
    ActivityFeedFilters, ActivityFeedPage, AggregatedCommit, AggregatedFeature,
    AggregatedFeatureError, AggregatedHandoff, AggregatedMemory, AggregatedMemoryAssociation,
    AggregatedProject, AggregatedQualityReflection, AggregatedSession, CacheStats, CommitFilters,
    Config, DashboardStats, DatabaseConnection, FeatureErrorFilters, FeatureFilters,
    GlobalSearchFilters, GlobalSearchResult, HandoffFilters, MemoryAssociationFilters,
    MemoryFilters, MemorySearchFilters, MemorySearchResult, ProjectFilters, QualityFilters,
    SessionFilters, Theme,
};
use conductor_db::{scan_for_databases, ConnectionPool, DiscoveredDb};
use conductor_watcher::DatabaseFileWatcher;

// ===================
// SYNC STATUS
// ===================

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub database_count: usize,
    pub last_changed_at: Option<i64>,
}

// ===================
// TRAY HELPER
// ===================

fn update_tray_tooltip(app: &AppHandle, db_count: usize, ts: Option<i64>) {
    let tooltip = if let Some(t) = ts {
        format!("Conductor — {db_count} database(s) — last sync: {t}")
    } else {
        format!("Conductor — {db_count} database(s)")
    };
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(&tooltip));
    }
}

// ===================
// LOCAL DTO
// ===================

/// IPC-visible payload for updating sync settings. Fields map 1-to-1 with
/// [`PartialSyncConfig`] but are owned here to satisfy the Tauri `Deserialize`
/// requirement without modifying the config crate.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSyncSettingsArgs {
    pub default_interval: Option<i64>,
    pub live_interval: Option<i64>,
    pub cache_ttl: Option<i64>,
}

impl From<UpdateSyncSettingsArgs> for PartialSyncConfig {
    fn from(a: UpdateSyncSettingsArgs) -> Self {
        Self {
            default_interval: a.default_interval,
            live_interval: a.live_interval,
            cache_ttl: a.cache_ttl,
        }
    }
}

// ===================
// APP STATE
// ===================

/// Tauri managed state aggregating all shared application resources.
pub struct AppState {
    pub cache: Arc<QueryCache>,
    pub pool: Arc<ConnectionPool>,
    pub watcher: Mutex<DatabaseFileWatcher>,
    pub config_manager: ConfigManager,
    pub databases: Mutex<Vec<DiscoveredDb>>,
    pub last_changed_at: Mutex<Option<i64>>,
}

// ===================
// CACHE KEY HELPER
// ===================

fn cache_key<T: Serialize>(cmd: &str, filters: &T) -> String {
    let filters_json = serde_json::to_string(filters).unwrap_or_default();
    format!("{cmd}:{filters_json}")
}

// Default TTL (30 seconds) used when no config value is readily available.
const DEFAULT_TTL_MS: i64 = 30_000;

// ===================
// QUERY COMMANDS (13)
// ===================

#[tauri::command]
fn get_projects(
    filters: ProjectFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedProject>, String> {
    let key = cache_key("get_projects", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedProject>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_projects(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_features(
    filters: FeatureFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedFeature>, String> {
    let key = cache_key("get_features", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedFeature>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_features(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_sessions(
    filters: SessionFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedSession>, String> {
    let key = cache_key("get_sessions", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedSession>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_sessions(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_memories(
    filters: MemoryFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedMemory>, String> {
    let key = cache_key("get_memories", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedMemory>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_memories(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_memory_associations(
    filters: MemoryAssociationFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedMemoryAssociation>, String> {
    let key = cache_key("get_memory_associations", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedMemoryAssociation>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_memory_associations(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_handoffs(
    filters: HandoffFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedHandoff>, String> {
    let key = cache_key("get_handoffs", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedHandoff>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_handoffs(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_commits(
    filters: CommitFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedCommit>, String> {
    let key = cache_key("get_commits", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedCommit>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_commits(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_feature_errors(
    filters: FeatureErrorFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedFeatureError>, String> {
    let key = cache_key("get_feature_errors", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedFeatureError>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_feature_errors(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_quality_reflections(
    filters: QualityFilters,
    state: State<'_, AppState>,
) -> Result<Vec<AggregatedQualityReflection>, String> {
    let key = cache_key("get_quality_reflections", &filters);
    if let Some(cached) = state.cache.get::<Vec<AggregatedQualityReflection>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::query_quality_reflections(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn get_stats(state: State<'_, AppState>) -> Result<DashboardStats, String> {
    let key = "get_stats:{}";
    if let Some(cached) = state.cache.get::<DashboardStats>(key) {
        return Ok(cached);
    }
    let result = conductor_db::query_stats(&state.pool).map_err(|e| e.to_string())?;
    state.cache.set(key, &result, DEFAULT_TTL_MS, vec![]);
    Ok(result)
}

#[tauri::command]
fn get_activity_feed(
    filters: ActivityFeedFilters,
    state: State<'_, AppState>,
) -> Result<ActivityFeedPage, String> {
    let key = cache_key("get_activity_feed", &filters);
    if let Some(cached) = state.cache.get::<ActivityFeedPage>(&key) {
        return Ok(cached);
    }
    let result =
        conductor_db::query_activity_feed(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &result, DEFAULT_TTL_MS, vec![]);
    Ok(result)
}

#[tauri::command]
fn search_memories_cmd(
    filters: MemorySearchFilters,
    state: State<'_, AppState>,
) -> Result<Vec<MemorySearchResult>, String> {
    let key = cache_key("search_memories_cmd", &filters);
    if let Some(cached) = state.cache.get::<Vec<MemorySearchResult>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::search_memories(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

#[tauri::command]
fn search_global_cmd(
    filters: GlobalSearchFilters,
    state: State<'_, AppState>,
) -> Result<Vec<GlobalSearchResult>, String> {
    let key = cache_key("search_global_cmd", &filters);
    if let Some(cached) = state.cache.get::<Vec<GlobalSearchResult>>(&key) {
        return Ok(cached);
    }
    let results =
        conductor_db::search_global(&state.pool, &filters).map_err(|e| e.to_string())?;
    state.cache.set(&key, &results, DEFAULT_TTL_MS, vec![]);
    Ok(results)
}

// ===================
// CONFIG COMMANDS (7)
// ===================

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> Result<Config, String> {
    state.config_manager.load_config().map_err(|e| e.to_string())
}

#[tauri::command]
fn update_scan_paths(
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Config, String> {
    state
        .config_manager
        .update_scan_paths(paths)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn add_scan_path(path: String, state: State<'_, AppState>) -> Result<Config, String> {
    state
        .config_manager
        .add_scan_path(path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_scan_path(path: String, state: State<'_, AppState>) -> Result<Config, String> {
    state
        .config_manager
        .remove_scan_path(&path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_theme(theme: Theme, state: State<'_, AppState>) -> Result<Config, String> {
    state
        .config_manager
        .update_theme(theme)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_sync_settings(
    sync: UpdateSyncSettingsArgs,
    state: State<'_, AppState>,
) -> Result<Config, String> {
    state
        .config_manager
        .update_sync_settings(sync.into())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn create_config(
    scan_paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Config, String> {
    state
        .config_manager
        .create_config(scan_paths)
        .map_err(|e| e.to_string())
}

// ===================
// CACHE / STATE COMMANDS (4)
// ===================

#[tauri::command]
fn get_cache_stats(state: State<'_, AppState>) -> Result<CacheStats, String> {
    Ok(state.cache.stats())
}

#[tauri::command]
fn clear_cache(state: State<'_, AppState>) {
    state.cache.clear();
}

#[tauri::command]
fn get_databases(state: State<'_, AppState>) -> Result<Vec<DatabaseConnection>, String> {
    Ok(state.pool.get_databases_meta())
}

#[tauri::command]
fn rescan_databases(state: State<'_, AppState>) -> Result<Vec<DatabaseConnection>, String> {
    // Load the current config to find scan paths.
    let config = state
        .config_manager
        .load_config()
        .map_err(|e| e.to_string())?;

    // Discover new databases.
    let discovered = scan_for_databases(&config);

    // Close all existing connections before updating the watcher.
    state.pool.close_all();

    // Open each discovered database in the pool.
    for db in &discovered {
        // Ignore individual open errors; continue with what succeeds.
        let _ = state.pool.open_database(&db.path);
    }

    // Update watcher: acquire lock, add watches for new paths.
    // We hold the watcher lock alone (never alongside databases lock) to avoid deadlocks.
    {
        let mut watcher = state
            .watcher
            .lock()
            .map_err(|_| "watcher lock poisoned".to_string())?;
        for db in &discovered {
            if let Some(conductor_dir) = db.path.parent() {
                let _ = watcher.watch(conductor_dir);
            }
        }
    }

    // Replace the stored discovered-database list.
    {
        let mut dbs = state
            .databases
            .lock()
            .map_err(|_| "databases lock poisoned".to_string())?;
        *dbs = discovered;
    }

    // Invalidate the entire cache since the set of databases has changed.
    state.cache.clear();

    Ok(state.pool.get_databases_meta())
}

// ===================
// SYNC STATUS COMMAND
// ===================

#[tauri::command]
fn get_sync_status(state: State<'_, AppState>) -> Result<SyncStatus, String> {
    let database_count = state.pool.get_databases_meta().len();
    let last_changed_at = state
        .last_changed_at
        .lock()
        .map_err(|_| "lock poisoned".to_string())?
        .clone();
    Ok(SyncStatus {
        database_count,
        last_changed_at,
    })
}

// ===================
// TAURI ENTRY POINT
// ===================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .menu(|app| {
            let about_item = PredefinedMenuItem::about(app, None, None)?;
            let preferences_item = MenuItem::with_id(app, "preferences", "Preferences...", true, Some("CmdOrCtrl+,"))?;
            let quit_item = PredefinedMenuItem::quit(app, None)?;
            let app_submenu = Submenu::with_id_and_items(
                app,
                "app_menu",
                "Conductor",
                true,
                &[
                    &about_item,
                    &PredefinedMenuItem::separator(app)?,
                    &preferences_item,
                    &PredefinedMenuItem::separator(app)?,
                    &quit_item,
                ],
            )?;
            Menu::with_items(app, &[&app_submenu])
        })
        .on_menu_event(|app, event| {
            if event.id() == "preferences" {
                let _ = app.emit("conductor:navigate", "/settings");
            }
        })
        .setup(|app| {
            // Load or create the application config.
            let config_mgr = ConfigManager::new().map_err(|e| format!("config error: {e}"))?;
            let config = config_mgr.load_config().map_err(|e| format!("config load error: {e}"))?;

            // Create the shared query cache.
            let cache = Arc::new(QueryCache::new());

            // Create the connection pool and open each discovered database.
            let pool = Arc::new(ConnectionPool::new());

            // Discover all conductor databases from the configured scan paths.
            let databases = scan_for_databases(&config);

            // Open each discovered database in the pool (errors are silently absorbed).
            for db in &databases {
                let _ = pool.open_database(&db.path);
            }

            // Build the system tray menu.
            let menu = tauri::menu::MenuBuilder::new(app)
                .text("show_window", "Show Window")
                .separator()
                .text("settings", "Settings")
                .separator()
                .text("quit", "Quit")
                .build()
                .map_err(|e| format!("menu error: {e}"))?;

            // Build the tray icon.
            let icon = app.default_window_icon().cloned();
            let mut tray_builder =
                tauri::tray::TrayIconBuilder::with_id("main").menu(&menu).tooltip("Conductor");
            if let Some(icon) = icon {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show_window" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "settings" => {
                        let _ = app.emit("conductor:navigate", "/settings");
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)
                .map_err(|e| format!("tray error: {e}"))?;

            // Build the event emitter closure that forwards DB-changed events to
            // the Tauri frontend and updates the tray tooltip.
            let app_handle = app.handle().clone();
            let emitter = move |payload: conductor_watcher::DbChangedPayload| {
                // Record the current timestamp in AppState.
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .ok();
                if let Some(state) = app_handle.try_state::<AppState>() {
                    if let Ok(mut ts) = state.last_changed_at.lock() {
                        *ts = now;
                    }
                    let db_count = state.pool.get_databases_meta().len();
                    let ts_val = state.last_changed_at.lock().ok().and_then(|g| *g);
                    update_tray_tooltip(&app_handle, db_count, ts_val);
                }
                let _ = app_handle.emit("conductor:db-changed", &payload);
            };

            // Construct the watcher.
            let mut watcher = DatabaseFileWatcher::new(Arc::clone(&cache), emitter)
                .map_err(|e| format!("watcher error: {e}"))?;

            // Start watching the `.conductor` directory for each discovered DB.
            for db in &databases {
                // db.path is .../project/.conductor/conductor.db
                // We want to watch .../project/.conductor/
                if let Some(conductor_dir) = db.path.parent() {
                    // Ignore watch errors (path may have disappeared between scan and watch).
                    let _ = watcher.watch(conductor_dir);
                }
            }

            // Register all managed state in a single AppState.
            app.manage(AppState {
                cache,
                pool,
                watcher: Mutex::new(watcher),
                config_manager: config_mgr,
                databases: Mutex::new(databases),
                last_changed_at: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Query commands
            get_projects,
            get_features,
            get_sessions,
            get_memories,
            get_memory_associations,
            get_handoffs,
            get_commits,
            get_feature_errors,
            get_quality_reflections,
            get_stats,
            get_activity_feed,
            search_memories_cmd,
            search_global_cmd,
            // Config commands
            get_config,
            update_scan_paths,
            add_scan_path,
            remove_scan_path,
            update_theme,
            update_sync_settings,
            create_config,
            // Cache / state commands
            get_cache_stats,
            clear_cache,
            get_databases,
            rescan_databases,
            // Sync status
            get_sync_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Conductor Desktop");
}
