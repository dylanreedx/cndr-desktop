use std::path::{Path, PathBuf};

use conductor_core::Config;

use crate::connection::derive_alias;

/// A database found during a directory scan.
#[derive(Debug, Clone)]
pub struct DiscoveredDb {
    pub path: PathBuf,
    pub alias: String,
}

/// Scan the configured paths for `.conductor/conductor.db` files.
///
/// Each entry in `config.scan_paths` is scanned up to `config.scan_depth`
/// levels deep.  I/O errors are silently absorbed; the function always
/// returns whatever was successfully found.
pub fn scan_for_databases(config: &Config) -> Vec<DiscoveredDb> {
    let max_depth = config.scan_depth.max(0) as u32;
    let mut results = Vec::new();

    for root in &config.scan_paths {
        let root_path = Path::new(root);
        scan_dir(root_path, 0, max_depth, &config.exclude_patterns, &mut results);
    }

    results
}

/// Recursively scan `dir` for `.conductor/conductor.db`.
///
/// - Checks `dir/.conductor/conductor.db` first.
/// - If `current_depth < max_depth`, recurses into non-excluded subdirectories.
/// - Symlinks are skipped (only plain directories are entered).
fn scan_dir(
    dir: &Path,
    current_depth: u32,
    max_depth: u32,
    exclude_patterns: &[String],
    results: &mut Vec<DiscoveredDb>,
) {
    // Check whether this directory contains a conductor database.
    let db_path = dir.join(".conductor").join("conductor.db");
    if db_path.is_file() {
        let alias = derive_alias(&db_path);
        results.push(DiscoveredDb {
            path: db_path,
            alias,
        });
    }

    // Stop descending once we have reached the depth limit.
    if current_depth >= max_depth {
        return;
    }

    let read_dir = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };

    for entry in read_dir {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        // Only descend into real directories (is_dir() returns false for symlinks
        // that point to a directory when called on the DirEntry metadata directly,
        // but to be safe we use entry.file_type() instead).
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };

        // Skip symlinks and non-directories.
        if !file_type.is_dir() {
            continue;
        }

        let child_path = entry.path();

        // Skip excluded directories (exact name match).
        if let Some(name) = child_path.file_name().and_then(|n| n.to_str())
            && exclude_patterns.iter().any(|p| p == name)
        {
            continue;
        }

        scan_dir(&child_path, current_depth + 1, max_depth, exclude_patterns, results);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::Path;

    use conductor_core::{Config, Theme};
    use conductor_core::SyncConfig;
    use tempfile::TempDir;

    use super::scan_for_databases;
    use crate::connection::derive_alias;

    // ---------------------------------------------------------------
    // Helpers
    // ---------------------------------------------------------------

    /// Build a minimal Config for tests.
    fn make_config(scan_paths: Vec<String>, scan_depth: i64, exclude_patterns: Vec<String>) -> Config {
        Config {
            scan_paths,
            scan_depth,
            exclude_patterns,
            sync: SyncConfig {
                default_interval: 30,
                live_interval: 5,
                cache_ttl: 300,
            },
            theme: Theme::System,
        }
    }

    /// Create a `.conductor/conductor.db` file at `base/subpath/.conductor/conductor.db`.
    /// If `subpath` is empty (""), creates it directly at `base/.conductor/conductor.db`.
    fn create_conductor_db(base: &Path, subpath: &str) {
        let project_dir = if subpath.is_empty() {
            base.to_path_buf()
        } else {
            base.join(subpath)
        };
        let conductor_dir = project_dir.join(".conductor");
        fs::create_dir_all(&conductor_dir)
            .expect("failed to create .conductor dir");
        fs::write(conductor_dir.join("conductor.db"), b"SQLite format 3\x00")
            .expect("failed to write conductor.db");
    }

    /// Collect all aliases from a scan result into a HashSet.
    fn aliases(results: &[super::DiscoveredDb]) -> HashSet<String> {
        results.iter().map(|d| d.alias.clone()).collect()
    }

    // ---------------------------------------------------------------
    // Test 1: empty scan_paths returns empty
    // ---------------------------------------------------------------
    #[test]
    fn scan_empty_scan_paths_returns_empty() {
        let config = make_config(vec![], 3, vec![]);
        let results = scan_for_databases(&config);
        assert!(results.is_empty(), "expected empty results for no scan paths");
    }

    // ---------------------------------------------------------------
    // Test 2: nonexistent scan path returns empty
    // ---------------------------------------------------------------
    #[test]
    fn scan_nonexistent_scan_path_returns_empty() {
        let config = make_config(
            vec!["/this/path/does/not/exist/at/all".to_string()],
            3,
            vec![],
        );
        let results = scan_for_databases(&config);
        assert!(results.is_empty(), "expected empty results for nonexistent path");
    }

    // ---------------------------------------------------------------
    // Test 3: finds db at root level (depth 0 relative to scan root)
    // ---------------------------------------------------------------
    #[test]
    fn scan_finds_db_at_root_level() {
        let tmp = TempDir::new().unwrap();
        let project = tmp.path().join("my-project");
        fs::create_dir_all(&project).unwrap();
        create_conductor_db(&project, "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            1,
            vec![],
        );
        let results = scan_for_databases(&config);
        assert_eq!(results.len(), 1, "expected exactly one database found");
        assert_eq!(results[0].alias, "my-project");
        assert!(results[0].path.is_file(), "path should point to an existing file");
    }

    // ---------------------------------------------------------------
    // Test 4: finds multiple projects
    // ---------------------------------------------------------------
    #[test]
    fn scan_finds_multiple_projects() {
        let tmp = TempDir::new().unwrap();
        create_conductor_db(&tmp.path().join("project-a"), "");
        create_conductor_db(&tmp.path().join("project-b"), "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            1,
            vec![],
        );
        let results = scan_for_databases(&config);
        assert_eq!(results.len(), 2, "expected two databases found");
        let found_aliases = aliases(&results);
        assert!(found_aliases.contains("project-a"), "project-a alias missing");
        assert!(found_aliases.contains("project-b"), "project-b alias missing");
    }

    // ---------------------------------------------------------------
    // Test 5: scan_depth 0 — project at depth 1 not found; db at root found
    // ---------------------------------------------------------------
    #[test]
    fn scan_respects_depth_zero() {
        let tmp = TempDir::new().unwrap();
        // Root-level db: scan_root/.conductor/conductor.db — should be found
        create_conductor_db(tmp.path(), "");
        // Depth-1 child: scan_root/child/.conductor/conductor.db — should NOT be found
        create_conductor_db(&tmp.path().join("child"), "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            0,
            vec![],
        );
        let results = scan_for_databases(&config);
        // scan_dir checks dir itself before recursing, so root db is found
        assert_eq!(results.len(), 1, "only root-level db should be found with depth 0");
    }

    // ---------------------------------------------------------------
    // Test 6: scan_depth 1 — project at depth 2 not found; at depth 1 found
    // ---------------------------------------------------------------
    #[test]
    fn scan_respects_depth_one() {
        let tmp = TempDir::new().unwrap();
        // Depth-1: scan_root/level1/.conductor/conductor.db — FOUND
        create_conductor_db(&tmp.path().join("level1"), "");
        // Depth-2: scan_root/level1/level2/.conductor/conductor.db — NOT found
        create_conductor_db(&tmp.path().join("level1").join("level2"), "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            1,
            vec![],
        );
        let results = scan_for_databases(&config);
        let found_aliases = aliases(&results);
        assert!(found_aliases.contains("level1"), "level1 should be found at depth 1");
        assert!(!found_aliases.contains("level2"), "level2 should NOT be found with scan_depth 1");
        assert_eq!(results.len(), 1, "exactly one result expected");
    }

    // ---------------------------------------------------------------
    // Test 7: excludes pattern-matched directories
    // ---------------------------------------------------------------
    #[test]
    fn scan_excludes_pattern_match() {
        let tmp = TempDir::new().unwrap();
        // node_modules dir should be excluded
        create_conductor_db(&tmp.path().join("node_modules"), "");
        // Regular project should still be found
        create_conductor_db(&tmp.path().join("my-app"), "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            1,
            vec!["node_modules".to_string()],
        );
        let results = scan_for_databases(&config);
        let found_aliases = aliases(&results);
        assert!(!found_aliases.contains("node_modules"), "node_modules should be excluded");
        assert!(found_aliases.contains("my-app"), "my-app should still be found");
        assert_eq!(results.len(), 1, "exactly one result expected");
    }

    // ---------------------------------------------------------------
    // Test 8: partial name does NOT match exclude pattern
    // ---------------------------------------------------------------
    #[test]
    fn scan_exclude_does_not_match_partial_name() {
        let tmp = TempDir::new().unwrap();
        // "my-node_modules" is not an exact match for "node_modules"
        create_conductor_db(&tmp.path().join("my-node_modules"), "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            1,
            vec!["node_modules".to_string()],
        );
        let results = scan_for_databases(&config);
        let found_aliases = aliases(&results);
        assert!(
            found_aliases.contains("my-node_modules"),
            "my-node_modules should NOT be excluded by the 'node_modules' pattern"
        );
        assert_eq!(results.len(), 1);
    }

    // ---------------------------------------------------------------
    // Test 9: multiple scan paths, each with one project
    // ---------------------------------------------------------------
    #[test]
    fn scan_multiple_scan_paths() {
        let tmp_a = TempDir::new().unwrap();
        let tmp_b = TempDir::new().unwrap();
        create_conductor_db(&tmp_a.path().join("project-alpha"), "");
        create_conductor_db(&tmp_b.path().join("project-beta"), "");

        let config = make_config(
            vec![
                tmp_a.path().to_string_lossy().to_string(),
                tmp_b.path().to_string_lossy().to_string(),
            ],
            1,
            vec![],
        );
        let results = scan_for_databases(&config);
        assert_eq!(results.len(), 2, "expected one project from each scan root");
        let found_aliases = aliases(&results);
        assert!(found_aliases.contains("project-alpha"));
        assert!(found_aliases.contains("project-beta"));
    }

    // ---------------------------------------------------------------
    // Test 10: alias matches derive_alias output
    // ---------------------------------------------------------------
    #[test]
    fn scan_returns_alias_from_project_dir_name() {
        let tmp = TempDir::new().unwrap();
        let project_name = "conductor-workspace";
        let project_dir = tmp.path().join(project_name);
        create_conductor_db(&project_dir, "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            1,
            vec![],
        );
        let results = scan_for_databases(&config);
        assert_eq!(results.len(), 1);

        let expected_alias = derive_alias(&results[0].path);
        assert_eq!(
            results[0].alias, expected_alias,
            "alias in DiscoveredDb must match derive_alias output"
        );
        assert_eq!(results[0].alias, project_name);
    }

    // ---------------------------------------------------------------
    // Test 11: conductor.db directly in scan root itself
    // ---------------------------------------------------------------
    #[test]
    fn scan_db_at_scan_root_itself() {
        let tmp = TempDir::new().unwrap();
        // Place .conductor/conductor.db directly inside the scan root (depth 0)
        create_conductor_db(tmp.path(), "");

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            0,
            vec![],
        );
        let results = scan_for_databases(&config);
        assert_eq!(results.len(), 1, "should find conductor.db at the scan root itself");
        assert!(results[0].path.is_file());
    }

    // ---------------------------------------------------------------
    // Test 12: unreadable directory — no panic, graceful skip (unix-only)
    // ---------------------------------------------------------------
    #[cfg(unix)]
    #[test]
    fn scan_skips_unreadable_directory() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = TempDir::new().unwrap();
        // Readable project
        create_conductor_db(&tmp.path().join("readable-project"), "");
        // Unreadable dir: no read or exec permission
        let unreadable = tmp.path().join("unreadable");
        fs::create_dir_all(&unreadable).unwrap();
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();

        let config = make_config(
            vec![tmp.path().to_string_lossy().to_string()],
            2,
            vec![],
        );

        // Must not panic; just silently skip unreadable dir
        let results = scan_for_databases(&config);

        // Restore permissions so TempDir cleanup can succeed
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o755)).unwrap();

        let found_aliases = aliases(&results);
        assert!(found_aliases.contains("readable-project"), "readable-project should be found");
        // unreadable dir has no db anyway (it's empty), so we just check no panic occurred
    }
}
