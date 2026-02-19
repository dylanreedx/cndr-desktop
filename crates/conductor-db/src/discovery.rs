use std::path::{Path, PathBuf};

use conductor_core::Config;

use crate::connection::derive_alias;

/// A database found during a directory scan.
#[derive(Debug, Clone)]
pub struct DiscoveredDb {
    pub path: PathBuf,
    pub alias: String,
}

/// Scan the configured paths for `.conductor/db.sqlite` files.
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

/// Recursively scan `dir` for `.conductor/db.sqlite`.
///
/// - Checks `dir/.conductor/db.sqlite` first.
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
    let db_path = dir.join(".conductor").join("db.sqlite");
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
        if let Some(name) = child_path.file_name().and_then(|n| n.to_str()) {
            if exclude_patterns.iter().any(|p| p == name) {
                continue;
            }
        }

        scan_dir(&child_path, current_depth + 1, max_depth, exclude_patterns, results);
    }
}
