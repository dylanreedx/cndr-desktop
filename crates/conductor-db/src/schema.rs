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
