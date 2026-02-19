use std::path::{Path, PathBuf};

use serde_json::Value;

pub use conductor_core::{Config, SyncConfig, Theme};

// ===================
// ERROR TYPE
// ===================

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("could not determine platform config directory")]
    DirNotFound,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type ConfigResult<T> = Result<T, ConfigError>;

// ===================
// CONSTANTS
// ===================

pub const CONFIG_FILENAME: &str = "conductor-station.config.json";
pub const CONFIG_APP_DIR: &str = "ConductorStation";

// ===================
// DEFAULT CONFIG
// ===================

pub fn default_config() -> Config {
    Config {
        scan_paths: vec![],
        scan_depth: 5,
        exclude_patterns: vec![
            "node_modules".to_string(),
            ".git".to_string(),
            "dist".to_string(),
            "build".to_string(),
            ".next".to_string(),
            ".svelte-kit".to_string(),
            "coverage".to_string(),
            "__pycache__".to_string(),
            ".venv".to_string(),
            "venv".to_string(),
        ],
        sync: SyncConfig {
            default_interval: 120_000,
            live_interval: 5_000,
            cache_ttl: 30_000,
        },
        theme: Theme::Dark,
    }
}

// ===================
// PARTIAL SYNC CONFIG
// ===================

#[derive(Debug, Default)]
pub struct PartialSyncConfig {
    pub default_interval: Option<i64>,
    pub live_interval: Option<i64>,
    pub cache_ttl: Option<i64>,
}

// ===================
// CONFIG MANAGER
// ===================

pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    /// Create a new ConfigManager. Checks CONDUCTOR_CONFIG_DIR env var first,
    /// then falls back to platform data dir + CONFIG_APP_DIR.
    pub fn new() -> ConfigResult<Self> {
        let config_dir = if let Ok(env_dir) = std::env::var("CONDUCTOR_CONFIG_DIR") {
            PathBuf::from(env_dir)
        } else {
            dirs::data_dir()
                .ok_or(ConfigError::DirNotFound)?
                .join(CONFIG_APP_DIR)
        };
        Ok(Self { config_dir })
    }

    /// Create a ConfigManager with a specific directory (useful for tests).
    pub fn with_dir(path: impl Into<PathBuf>) -> Self {
        Self {
            config_dir: path.into(),
        }
    }

    /// Returns the config directory path.
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    /// Returns the full path to the config file.
    pub fn config_path(&self) -> PathBuf {
        self.config_dir.join(CONFIG_FILENAME)
    }

    /// Returns true if the config file exists on disk.
    pub fn config_exists(&self) -> bool {
        self.config_path().exists()
    }

    /// Load config from disk. If the file is missing, returns default_config().
    /// If the file exists, merges it with defaults (file values override defaults).
    pub fn load_config(&self) -> ConfigResult<Config> {
        let path = self.config_path();
        if !path.exists() {
            return Ok(default_config());
        }

        let content = std::fs::read_to_string(&path)?;
        let file_value: Value = serde_json::from_str(&content)?;

        // Start with default serialized as Value
        let mut base = serde_json::to_value(default_config())?;

        // Deep-merge file values onto the base
        merge_json(&mut base, file_value);

        // Deserialize the merged value into Config
        let config: Config = serde_json::from_value(base)?;
        Ok(config)
    }

    /// Save config to disk, creating the directory if needed.
    pub fn save_config(&self, config: &Config) -> ConfigResult<()> {
        std::fs::create_dir_all(&self.config_dir)?;
        let content = serde_json::to_string_pretty(config)?;
        std::fs::write(self.config_path(), content)?;
        Ok(())
    }

    /// Create a new config with the given scan_paths, save it, and return it.
    pub fn create_config(&self, scan_paths: Vec<String>) -> ConfigResult<Config> {
        let mut config = default_config();
        config.scan_paths = scan_paths;
        self.save_config(&config)?;
        Ok(config)
    }

    /// Replace the scan_paths in the current config, save, and return.
    pub fn update_scan_paths(&self, scan_paths: Vec<String>) -> ConfigResult<Config> {
        let mut config = self.load_config()?;
        config.scan_paths = scan_paths;
        self.save_config(&config)?;
        Ok(config)
    }

    /// Add a path to scan_paths if not already present, save, and return.
    pub fn add_scan_path(&self, path: String) -> ConfigResult<Config> {
        let mut config = self.load_config()?;
        if !config.scan_paths.contains(&path) {
            config.scan_paths.push(path);
            self.save_config(&config)?;
        }
        Ok(config)
    }

    /// Remove a path from scan_paths (no-op if absent), save, and return.
    pub fn remove_scan_path(&self, path: &str) -> ConfigResult<Config> {
        let mut config = self.load_config()?;
        let before_len = config.scan_paths.len();
        config.scan_paths.retain(|p| p != path);
        if config.scan_paths.len() != before_len {
            self.save_config(&config)?;
        }
        Ok(config)
    }

    /// Update the theme in the config, save, and return.
    pub fn update_theme(&self, theme: Theme) -> ConfigResult<Config> {
        let mut config = self.load_config()?;
        config.theme = theme;
        self.save_config(&config)?;
        Ok(config)
    }

    /// Apply a partial sync config update, save, and return.
    pub fn update_sync_settings(&self, sync: PartialSyncConfig) -> ConfigResult<Config> {
        let mut config = self.load_config()?;
        if let Some(v) = sync.default_interval {
            config.sync.default_interval = v;
        }
        if let Some(v) = sync.live_interval {
            config.sync.live_interval = v;
        }
        if let Some(v) = sync.cache_ttl {
            config.sync.cache_ttl = v;
        }
        self.save_config(&config)?;
        Ok(config)
    }

    /// Delete the config file if it exists (no-op if absent).
    pub fn delete_config(&self) -> ConfigResult<()> {
        let path = self.config_path();
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
}

// ===================
// MERGE HELPER
// ===================

fn merge_json(base: &mut Value, overlay: Value) {
    if let (Value::Object(base_map), Value::Object(overlay_map)) = (base, overlay) {
        for (key, value) in overlay_map {
            if value.is_object() && base_map.contains_key(&key) {
                merge_json(base_map.get_mut(&key).unwrap(), value);
            } else {
                base_map.insert(key, value);
            }
        }
    }
}

// ===================
// TESTS
// ===================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn default_config_values_correct() {
        let cfg = default_config();
        assert!(cfg.scan_paths.is_empty());
        assert_eq!(cfg.scan_depth, 5);
        assert!(cfg.exclude_patterns.contains(&"node_modules".to_string()));
        assert!(cfg.exclude_patterns.contains(&".git".to_string()));
        assert!(cfg.exclude_patterns.contains(&"dist".to_string()));
        assert!(cfg.exclude_patterns.contains(&"build".to_string()));
        assert!(cfg.exclude_patterns.contains(&".next".to_string()));
        assert!(cfg.exclude_patterns.contains(&".svelte-kit".to_string()));
        assert!(cfg.exclude_patterns.contains(&"coverage".to_string()));
        assert!(cfg.exclude_patterns.contains(&"__pycache__".to_string()));
        assert!(cfg.exclude_patterns.contains(&".venv".to_string()));
        assert!(cfg.exclude_patterns.contains(&"venv".to_string()));
        assert_eq!(cfg.sync.default_interval, 120_000);
        assert_eq!(cfg.sync.live_interval, 5_000);
        assert_eq!(cfg.sync.cache_ttl, 30_000);
        assert!(matches!(cfg.theme, Theme::Dark));
    }

    #[test]
    fn config_exists_false_then_true_after_save() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        assert!(!mgr.config_exists());
        mgr.save_config(&default_config()).unwrap();
        assert!(mgr.config_exists());
    }

    #[test]
    fn load_config_returns_defaults_when_file_absent() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        let cfg = mgr.load_config().unwrap();
        let defaults = default_config();
        assert_eq!(cfg.scan_depth, defaults.scan_depth);
        assert_eq!(cfg.sync.default_interval, defaults.sync.default_interval);
        assert!(matches!(cfg.theme, Theme::Dark));
    }

    #[test]
    fn save_and_load_config_roundtrip() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        let mut cfg = default_config();
        cfg.scan_paths = vec!["/home/user/projects".to_string()];
        cfg.scan_depth = 3;
        cfg.theme = Theme::Light;
        mgr.save_config(&cfg).unwrap();
        let loaded = mgr.load_config().unwrap();
        assert_eq!(loaded.scan_paths, vec!["/home/user/projects".to_string()]);
        assert_eq!(loaded.scan_depth, 3);
        assert!(matches!(loaded.theme, Theme::Light));
    }

    #[test]
    fn load_config_merges_partial_json_scan_depth() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        // Write a file with only scanDepth changed
        let partial = r#"{"scanDepth": 10}"#;
        std::fs::create_dir_all(dir.path()).unwrap();
        std::fs::write(mgr.config_path(), partial).unwrap();
        let cfg = mgr.load_config().unwrap();
        assert_eq!(cfg.scan_depth, 10);
        // Other defaults should be preserved
        assert_eq!(cfg.sync.default_interval, 120_000);
        assert!(matches!(cfg.theme, Theme::Dark));
    }

    #[test]
    fn load_config_merges_partial_sync() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        // Write a file with only liveInterval in sync changed
        let partial = r#"{"sync": {"liveInterval": 9999}}"#;
        std::fs::create_dir_all(dir.path()).unwrap();
        std::fs::write(mgr.config_path(), partial).unwrap();
        let cfg = mgr.load_config().unwrap();
        assert_eq!(cfg.sync.live_interval, 9999);
        // Other sync fields should be preserved from defaults
        assert_eq!(cfg.sync.default_interval, 120_000);
        assert_eq!(cfg.sync.cache_ttl, 30_000);
    }

    #[test]
    fn load_config_with_invalid_json_returns_err() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        std::fs::create_dir_all(dir.path()).unwrap();
        std::fs::write(mgr.config_path(), "not valid json {{{{").unwrap();
        let result = mgr.load_config();
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ConfigError::Json(_)));
    }

    #[test]
    fn create_config_sets_scan_paths() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        let paths = vec!["/projects".to_string(), "/work".to_string()];
        let cfg = mgr.create_config(paths.clone()).unwrap();
        assert_eq!(cfg.scan_paths, paths);
        assert!(mgr.config_exists());
        let loaded = mgr.load_config().unwrap();
        assert_eq!(loaded.scan_paths, paths);
    }

    #[test]
    fn update_scan_paths_replaces_paths() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        mgr.create_config(vec!["/old".to_string()]).unwrap();
        let new_paths = vec!["/new1".to_string(), "/new2".to_string()];
        let cfg = mgr.update_scan_paths(new_paths.clone()).unwrap();
        assert_eq!(cfg.scan_paths, new_paths);
        let loaded = mgr.load_config().unwrap();
        assert_eq!(loaded.scan_paths, new_paths);
    }

    #[test]
    fn add_scan_path_adds_new_ignores_duplicate() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        // Start with empty
        let cfg = mgr.add_scan_path("/projects".to_string()).unwrap();
        assert_eq!(cfg.scan_paths, vec!["/projects".to_string()]);
        // Add again — should be ignored
        let cfg2 = mgr.add_scan_path("/projects".to_string()).unwrap();
        assert_eq!(cfg2.scan_paths.len(), 1);
        assert_eq!(cfg2.scan_paths[0], "/projects");
        // Add a different path
        let cfg3 = mgr.add_scan_path("/work".to_string()).unwrap();
        assert_eq!(cfg3.scan_paths.len(), 2);
    }

    #[test]
    fn remove_scan_path_removes_no_op_for_absent() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        mgr.create_config(vec!["/a".to_string(), "/b".to_string()]).unwrap();
        let cfg = mgr.remove_scan_path("/a").unwrap();
        assert_eq!(cfg.scan_paths, vec!["/b".to_string()]);
        // Remove absent path — no-op
        let cfg2 = mgr.remove_scan_path("/not-there").unwrap();
        assert_eq!(cfg2.scan_paths, vec!["/b".to_string()]);
    }

    #[test]
    fn update_theme_changes_theme() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        let cfg = mgr.update_theme(Theme::Light).unwrap();
        assert!(matches!(cfg.theme, Theme::Light));
        let loaded = mgr.load_config().unwrap();
        assert!(matches!(loaded.theme, Theme::Light));
        // Switch to System
        let cfg2 = mgr.update_theme(Theme::System).unwrap();
        assert!(matches!(cfg2.theme, Theme::System));
    }

    #[test]
    fn update_sync_settings_partial_update() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        let partial = PartialSyncConfig {
            default_interval: Some(60_000),
            live_interval: None,
            cache_ttl: Some(15_000),
        };
        let cfg = mgr.update_sync_settings(partial).unwrap();
        assert_eq!(cfg.sync.default_interval, 60_000);
        assert_eq!(cfg.sync.live_interval, 5_000); // unchanged default
        assert_eq!(cfg.sync.cache_ttl, 15_000);
    }

    #[test]
    fn delete_config_removes_file() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        mgr.save_config(&default_config()).unwrap();
        assert!(mgr.config_exists());
        mgr.delete_config().unwrap();
        assert!(!mgr.config_exists());
    }

    #[test]
    fn delete_config_no_op_when_absent() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        assert!(!mgr.config_exists());
        // Should not error
        let result = mgr.delete_config();
        assert!(result.is_ok());
    }

    #[test]
    fn config_path_ends_with_config_filename() {
        let dir = tempdir().unwrap();
        let mgr = ConfigManager::with_dir(dir.path());
        let path = mgr.config_path();
        assert!(path.ends_with(CONFIG_FILENAME));
    }

    #[test]
    fn save_creates_directory_if_absent() {
        let dir = tempdir().unwrap();
        let nested = dir.path().join("deep").join("nested").join("dir");
        let mgr = ConfigManager::with_dir(&nested);
        assert!(!nested.exists());
        mgr.save_config(&default_config()).unwrap();
        assert!(nested.exists());
        assert!(mgr.config_exists());
    }
}
