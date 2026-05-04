use rusqlite::Connection;
use crate::error::DbResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaVersion {
    V1,
    V2,
}

pub fn is_valid_conductor_db(conn: &Connection) -> DbResult<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'projects'",
        [],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn detect_schema_version(conn: &Connection) -> DbResult<SchemaVersion> {
    let has_assoc_table: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'memory_associations'",
        [],
        |row| row.get(0),
    )?;
    if has_assoc_table == 0 {
        return Ok(SchemaVersion::V1);
    }

    let mut stmt = conn.prepare("PRAGMA table_info(memories)")?;
    let has_memory_type = stmt
        .query_map([], |row| {
            let name: String = row.get(1)?;
            Ok(name)
        })?
        .any(|r| r.map(|n| n == "memory_type").unwrap_or(false));

    if has_memory_type {
        Ok(SchemaVersion::V2)
    } else {
        Ok(SchemaVersion::V1)
    }
}

/// Tracks which optional columns exist in the `features` table.
/// Older conductor databases may lack session_id, commit_hash, archive_reason.
#[derive(Debug, Clone, Copy)]
pub struct FeatureTableColumns {
    pub has_session_id: bool,
    pub has_commit_hash: bool,
    pub has_archive_reason: bool,
}

impl Default for FeatureTableColumns {
    fn default() -> Self {
        Self {
            has_session_id: true,
            has_commit_hash: true,
            has_archive_reason: true,
        }
    }
}

pub fn detect_feature_columns(conn: &Connection) -> FeatureTableColumns {
    let mut cols = FeatureTableColumns {
        has_session_id: false,
        has_commit_hash: false,
        has_archive_reason: false,
    };

    let Ok(mut stmt) = conn.prepare("PRAGMA table_info(features)") else {
        return cols;
    };

    let Ok(rows) = stmt.query_map([], |row| {
        let name: String = row.get(1)?;
        Ok(name)
    }) else {
        return cols;
    };

    for name in rows.flatten() {
        match name.as_str() {
            "session_id" => cols.has_session_id = true,
            "commit_hash" => cols.has_commit_hash = true,
            "archive_reason" => cols.has_archive_reason = true,
            _ => {}
        }
    }

    cols
}

/// Tracks which optional columns exist in the `memories` table.
#[derive(Debug, Clone, Copy)]
pub struct MemoryTableColumns {
    pub has_importance: bool,
    pub has_tags: bool,
}

impl Default for MemoryTableColumns {
    fn default() -> Self {
        Self {
            has_importance: true,
            has_tags: true,
        }
    }
}

pub fn detect_memory_columns(conn: &Connection) -> MemoryTableColumns {
    let mut cols = MemoryTableColumns {
        has_importance: false,
        has_tags: false,
    };

    let Ok(mut stmt) = conn.prepare("PRAGMA table_info(memories)") else {
        return cols;
    };

    let Ok(rows) = stmt.query_map([], |row| {
        let name: String = row.get(1)?;
        Ok(name)
    }) else {
        return cols;
    };

    for name in rows.flatten() {
        match name.as_str() {
            "importance" => cols.has_importance = true,
            "tags" => cols.has_tags = true,
            _ => {}
        }
    }

    cols
}

/// Build the SELECT column list for features, using NULL for missing columns.
pub fn feature_select_columns(cols: &FeatureTableColumns) -> String {
    let base = "id, project_id, category, phase, description, steps, depends_on, status, \
                priority, attempt_count, last_error, updated_at";
    let sid = if cols.has_session_id { ", session_id" } else { ", NULL AS session_id" };
    let ch = if cols.has_commit_hash { ", commit_hash" } else { ", NULL AS commit_hash" };
    let ar = if cols.has_archive_reason { ", archive_reason" } else { ", NULL AS archive_reason" };
    format!("{base}{sid}{ch}{ar}")
}

pub fn normalize_memory_importance(raw: Option<i64>) -> f64 {
    match raw {
        Some(v) => v as f64 / 10.0,
        None => 0.5,
    }
}

pub fn normalize_memory_type(raw: Option<String>) -> String {
    raw.unwrap_or_else(|| "general".to_string())
}

pub fn normalize_memory_access_count(raw: Option<i64>) -> i64 {
    raw.unwrap_or(0)
}

pub fn is_legacy_memory_row(memory_type: Option<&str>, importance: Option<i64>) -> bool {
    memory_type.is_none() && importance.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- normalize_memory_importance ---

    #[test]
    fn normalize_importance_none_returns_half() {
        assert_eq!(normalize_memory_importance(None), 0.5);
    }

    #[test]
    fn normalize_importance_zero_returns_zero() {
        assert_eq!(normalize_memory_importance(Some(0)), 0.0);
    }

    #[test]
    fn normalize_importance_ten_returns_one() {
        assert_eq!(normalize_memory_importance(Some(10)), 1.0);
    }

    #[test]
    fn normalize_importance_seven_returns_point_seven() {
        assert!((normalize_memory_importance(Some(7)) - 0.7).abs() < f64::EPSILON);
    }

    #[test]
    fn normalize_importance_negative_returns_negative() {
        assert!((normalize_memory_importance(Some(-5)) - (-0.5)).abs() < f64::EPSILON);
    }

    // --- normalize_memory_type ---

    #[test]
    fn normalize_type_none_returns_general() {
        assert_eq!(normalize_memory_type(None), "general");
    }

    #[test]
    fn normalize_type_some_returns_value() {
        assert_eq!(normalize_memory_type(Some("pattern".to_string())), "pattern");
    }

    #[test]
    fn normalize_type_empty_string_returns_empty() {
        assert_eq!(normalize_memory_type(Some(String::new())), "");
    }

    // --- normalize_memory_access_count ---

    #[test]
    fn normalize_access_count_none_returns_zero() {
        assert_eq!(normalize_memory_access_count(None), 0);
    }

    #[test]
    fn normalize_access_count_some_returns_value() {
        assert_eq!(normalize_memory_access_count(Some(42)), 42);
    }

    // --- is_legacy_memory_row ---

    #[test]
    fn legacy_row_both_none() {
        assert!(is_legacy_memory_row(None, None));
    }

    #[test]
    fn legacy_row_type_present_not_legacy() {
        assert!(!is_legacy_memory_row(Some("pattern"), None));
    }

    #[test]
    fn legacy_row_importance_present_not_legacy() {
        assert!(!is_legacy_memory_row(None, Some(7)));
    }

    #[test]
    fn legacy_row_both_present_not_legacy() {
        assert!(!is_legacy_memory_row(Some("general"), Some(5)));
    }
}
