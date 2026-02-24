use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, types::ToSql};

use std::collections::HashMap;

use conductor_core::{
    ActivityFeedFilters, ActivityFeedPage, ActivityItem, AggregatedCommit, AggregatedFeature,
    AggregatedFeatureError, AggregatedHandoff, AggregatedMemory, AggregatedMemoryAssociation,
    AggregatedProject, AggregatedQualityReflection, AggregatedSession, CommitFilters,
    DashboardStats, ErrorType, FeatureErrorFilters, FeatureFilters, FeatureStatus,
    GlobalSearchFilters, GlobalSearchResult, HandoffFilters, MemoryAssociationFilters,
    MemoryFilters, MemoryRelation, MemorySearchFilters, MemorySearchResult, ProjectFilters,
    QualityFilters, ReflectionType, SessionFilters, SessionStatus, ENTITY_KIND_ERROR,
    ENTITY_KIND_FEATURE, ENTITY_KIND_MEMORY, ENTITY_KIND_PROJECT, ENTITY_KIND_SESSION,
    decode_activity_cursor, encode_activity_cursor, get_effective_session_status, make_composite_id,
    parse_composite_id,
};

use crate::connection::ConnectionPool;
use crate::error::DbResult;
use crate::schema::SchemaVersion;
use crate::schema::{
    normalize_memory_access_count, normalize_memory_importance, normalize_memory_type,
};

// ============================================================
// PRIVATE HELPERS
// ============================================================

fn build_where(conditions: &[String]) -> String {
    if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    }
}

fn table_has_column(conn: &rusqlite::Connection, table: &str, column: &str) -> DbResult<bool> {
    // table names are internal constants from this module, not user input
    let sql = format!("SELECT 1 FROM pragma_table_info('{table}') WHERE name = ?1 LIMIT 1");
    let exists = conn
        .query_row(&sql, rusqlite::params![column], |_| Ok(()))
        .optional()?
        .is_some();
    Ok(exists)
}

fn extract_local_id<'a>(composite: &'a str, alias: &str) -> Option<&'a str> {
    parse_composite_id(composite).and_then(|(a, id)| if a == alias { Some(id) } else { None })
}

fn parse_feature_status(s: &str) -> FeatureStatus {
    match s {
        "pending" => FeatureStatus::Pending,
        "in_progress" => FeatureStatus::InProgress,
        "passed" => FeatureStatus::Passed,
        "failed" => FeatureStatus::Failed,
        "blocked" => FeatureStatus::Blocked,
        "archived" => FeatureStatus::Archived,
        _ => FeatureStatus::Pending,
    }
}

fn feature_status_to_str(status: &FeatureStatus) -> &'static str {
    match status {
        FeatureStatus::Pending => "pending",
        FeatureStatus::InProgress => "in_progress",
        FeatureStatus::Passed => "passed",
        FeatureStatus::Failed => "failed",
        FeatureStatus::Blocked => "blocked",
        FeatureStatus::Archived => "archived",
    }
}

fn parse_session_status(s: &str) -> SessionStatus {
    match s {
        "active" => SessionStatus::Active,
        "completed" => SessionStatus::Completed,
        _ => SessionStatus::Pending,
    }
}

fn parse_memory_relation(s: &str) -> MemoryRelation {
    match s {
        "updates" => MemoryRelation::Updates,
        "contradicts" => MemoryRelation::Contradicts,
        "related_to" => MemoryRelation::RelatedTo,
        "part_of" => MemoryRelation::PartOf,
        _ => MemoryRelation::RelatedTo,
    }
}

fn memory_relation_to_str(relation: &MemoryRelation) -> &'static str {
    match relation {
        MemoryRelation::Updates => "updates",
        MemoryRelation::Contradicts => "contradicts",
        MemoryRelation::RelatedTo => "related_to",
        MemoryRelation::PartOf => "part_of",
    }
}

fn parse_error_type(s: &str) -> ErrorType {
    match s {
        "test_failure" => ErrorType::TestFailure,
        "build_error" => ErrorType::BuildError,
        "runtime_error" => ErrorType::RuntimeError,
        "blocked" => ErrorType::Blocked,
        _ => ErrorType::Other,
    }
}

fn error_type_to_str(et: &ErrorType) -> &'static str {
    match et {
        ErrorType::TestFailure => "test_failure",
        ErrorType::BuildError => "build_error",
        ErrorType::RuntimeError => "runtime_error",
        ErrorType::Blocked => "blocked",
        ErrorType::Other => "other",
    }
}

fn parse_reflection_type(s: &str) -> ReflectionType {
    match s {
        "session_complete" => ReflectionType::SessionComplete,
        "handoff" => ReflectionType::Handoff,
        _ => ReflectionType::FeatureComplete,
    }
}

fn reflection_type_to_str(rt: &ReflectionType) -> &'static str {
    match rt {
        ReflectionType::FeatureComplete => "feature_complete",
        ReflectionType::SessionComplete => "session_complete",
        ReflectionType::Handoff => "handoff",
    }
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ============================================================
// 1. QUERY PROJECTS
// ============================================================

pub fn query_projects(
    pool: &ConnectionPool,
    filters: &ProjectFilters,
) -> DbResult<Vec<AggregatedProject>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pt) = filters.project_type {
            conditions.push("project_type = ?".to_string());
            params.push(Box::new(pt.clone()));
        }

        if let Some(ref search) = filters.search {
            let pattern = format!("%{search}%");
            conditions.push("(name LIKE ? OR workspace_path LIKE ?)".to_string());
            params.push(Box::new(pattern.clone()));
            params.push(Box::new(pattern));
        }

        let where_clause = build_where(&conditions);
        let sql = format!(
            "SELECT id, name, project_type, workspace_path, depends_on, ready_threshold, created_at FROM projects{where_clause}"
        );

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let name: String = row.get(1)?;
                    let project_type: String = row.get(2)?;
                    let workspace_path: Option<String> = row.get(3)?;
                    let depends_on: Option<String> = row.get(4)?;
                    let ready_threshold: i64 = row.get(5)?;
                    let created_at: i64 = row.get(6)?;
                    Ok((
                        id,
                        name,
                        project_type,
                        workspace_path,
                        depends_on,
                        ready_threshold,
                        created_at,
                    ))
                },
            )?;

            for row in rows {
                let (id, name, project_type, workspace_path, depends_on, ready_threshold, created_at) =
                    row?;
                let meta_id = make_composite_id(alias, &id);
                let display_name = format!("{name} ({alias})");
                results.push(AggregatedProject {
                    id,
                    name,
                    project_type,
                    workspace_path,
                    depends_on,
                    ready_threshold,
                    created_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    display_name,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 2. QUERY FEATURES
// ============================================================

pub fn query_features(
    pool: &ConnectionPool,
    filters: &FeatureFilters,
) -> DbResult<Vec<AggregatedFeature>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions.push("project_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref status) = filters.status {
            conditions.push("status = ?".to_string());
            params.push(Box::new(feature_status_to_str(status).to_string()));
        }

        // include_archived defaults to false (exclude archived unless requested)
        let include_archived = filters.include_archived.unwrap_or(false);
        if !include_archived && filters.status.is_none() {
            conditions.push("status != 'archived'".to_string());
        }

        if let Some(phase) = filters.phase {
            conditions.push("phase = ?".to_string());
            params.push(Box::new(phase));
        }

        if let Some(ref category) = filters.category {
            conditions.push("category = ?".to_string());
            params.push(Box::new(category.clone()));
        }

        if let Some(ref search) = filters.search {
            let pattern = format!("%{search}%");
            conditions.push("description LIKE ?".to_string());
            params.push(Box::new(pattern));
        }

        let where_clause = build_where(&conditions);

        db.with_conn(|conn| {
            let archive_reason_expr = if table_has_column(conn, "features", "archive_reason")? {
                "archive_reason"
            } else {
                "NULL AS archive_reason"
            };
            let mut sql = format!(
                "SELECT id, project_id, category, phase, description, steps, depends_on, status, priority, attempt_count, last_error, updated_at, session_id, commit_hash, {archive_reason_expr} FROM features{where_clause}"
            );

            if let Some(limit) = filters.limit {
                sql.push_str(&format!(" LIMIT {limit}"));
                if let Some(offset) = filters.offset {
                    sql.push_str(&format!(" OFFSET {offset}"));
                }
            }

            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let project_id: String = row.get(1)?;
                    let category: String = row.get(2)?;
                    let phase: i64 = row.get(3)?;
                    let description: String = row.get(4)?;
                    let steps: Option<String> = row.get(5)?;
                    let depends_on: Option<String> = row.get(6)?;
                    let status_str: String = row.get(7)?;
                    let priority: i64 = row.get(8)?;
                    let attempt_count: i64 = row.get(9)?;
                    let last_error: Option<String> = row.get(10)?;
                    let updated_at: Option<i64> = row.get(11)?;
                    let session_id: Option<String> = row.get(12)?;
                    let commit_hash: Option<String> = row.get(13)?;
                    let archive_reason: Option<String> = row.get(14)?;
                    Ok((
                        id,
                        project_id,
                        category,
                        phase,
                        description,
                        steps,
                        depends_on,
                        status_str,
                        priority,
                        attempt_count,
                        last_error,
                        updated_at,
                        session_id,
                        commit_hash,
                        archive_reason,
                    ))
                },
            )?;

            for row in rows {
                let (
                    id,
                    project_id,
                    category,
                    phase,
                    description,
                    steps,
                    depends_on,
                    status_str,
                    priority,
                    attempt_count,
                    last_error,
                    updated_at,
                    session_id,
                    commit_hash,
                    archive_reason,
                ) = row?;
                let meta_id = make_composite_id(alias, &id);
                let agg_project_id = make_composite_id(alias, &project_id);
                results.push(AggregatedFeature {
                    id,
                    project_id,
                    category,
                    phase,
                    description,
                    steps,
                    depends_on,
                    status: parse_feature_status(&status_str),
                    priority,
                    attempt_count,
                    last_error,
                    updated_at,
                    session_id,
                    commit_hash,
                    archive_reason,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    agg_project_id,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 3. QUERY SESSIONS
// ============================================================

pub fn query_sessions(
    pool: &ConnectionPool,
    filters: &SessionFilters,
) -> DbResult<Vec<AggregatedSession>> {
    let mut results = Vec::new();
    let now = now_secs();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions.push("project_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        let where_clause = build_where(&conditions);
        let mut sql = format!(
            "SELECT id, project_id, session_number, status, is_initializer, started_at, completed_at, progress_notes FROM sessions{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let project_id: String = row.get(1)?;
                    let session_number: i64 = row.get(2)?;
                    let status_str: String = row.get(3)?;
                    let is_initializer: i64 = row.get(4)?;
                    let started_at: Option<i64> = row.get(5)?;
                    let completed_at: Option<i64> = row.get(6)?;
                    let progress_notes: Option<String> = row.get(7)?;
                    Ok((
                        id,
                        project_id,
                        session_number,
                        status_str,
                        is_initializer,
                        started_at,
                        completed_at,
                        progress_notes,
                    ))
                },
            )?;

            for row in rows {
                let (
                    id,
                    project_id,
                    session_number,
                    status_str,
                    is_initializer,
                    started_at,
                    completed_at,
                    progress_notes,
                ) = row?;
                let status = parse_session_status(&status_str);

                // Compute effective status for post-filter
                let session_for_status = conductor_core::Session {
                    id: id.clone(),
                    project_id: project_id.clone(),
                    session_number,
                    status: status.clone(),
                    is_initializer,
                    started_at,
                    completed_at,
                    progress_notes: progress_notes.clone(),
                };
                let effective = get_effective_session_status(&session_for_status, now);

                if let Some(ref wanted) = filters.status
                    && &effective != wanted
                {
                    continue;
                }

                let meta_id = make_composite_id(alias, &id);
                let agg_project_id = make_composite_id(alias, &project_id);
                let display_status = if effective != status {
                    Some(effective)
                } else {
                    None
                };

                results.push(AggregatedSession {
                    id,
                    project_id,
                    session_number,
                    status,
                    is_initializer,
                    started_at,
                    completed_at,
                    progress_notes,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    agg_project_id,
                    display_status,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 4. QUERY MEMORIES
// ============================================================

pub fn query_memories(
    pool: &ConnectionPool,
    filters: &MemoryFilters,
) -> DbResult<Vec<AggregatedMemory>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let is_v2 = db.schema_version == SchemaVersion::V2;
        let has_memory_importance =
            db.with_conn(|conn| table_has_column(conn, "memories", "importance"))?;

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions.push("project_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if is_v2 {
            if let Some(ref mt) = filters.memory_type {
                conditions.push("memory_type = ?".to_string());
                params.push(Box::new(mt.clone()));
            }

            if let Some(min_imp) = filters.min_importance {
                if has_memory_importance {
                    conditions.push("importance >= ?".to_string());
                    params.push(Box::new(min_imp));
                } else if min_imp > 0.5 {
                    // Legacy DBs without `importance` effectively default to 0.5
                    conditions.push("1 = 0".to_string());
                }
            }

            if let Some(ref tags) = filters.tags {
                for tag in tags {
                    let pattern = format!("%{tag}%");
                    conditions.push("tags LIKE ?".to_string());
                    params.push(Box::new(pattern));
                }
            }
        } else {
            // V1: importance stored as integer (0-10), scale min_importance
            if let Some(min_imp) = filters.min_importance {
                if has_memory_importance {
                    let min_int = (min_imp * 10.0) as i64;
                    conditions.push("importance >= ?".to_string());
                    params.push(Box::new(min_int));
                } else if min_imp > 0.5 {
                    // Legacy DBs without `importance` effectively default to 0.5
                    conditions.push("1 = 0".to_string());
                }
            }
        }

        let where_clause = build_where(&conditions);

        let (sql, row_is_v2) = if is_v2 {
            let importance_expr = if has_memory_importance {
                "importance"
            } else {
                "0.5 AS importance"
            };
            (
                format!(
                    "SELECT id, project_id, name, content, tags, memory_type, {importance_expr}, access_count, created_at, last_accessed_at FROM memories{where_clause}"
                ),
                true,
            )
        } else {
            let importance_expr = if has_memory_importance {
                "importance"
            } else {
                "NULL AS importance"
            };
            (
                format!(
                    "SELECT id, project_id, name, content, {importance_expr} FROM memories{where_clause}"
                ),
                false,
            )
        };

        let mut sql_with_limit = sql;
        if let Some(limit) = filters.limit {
            sql_with_limit.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql_with_limit)?;

            if row_is_v2 {
                let rows = stmt.query_map(
                    rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                    |row| {
                        let id: String = row.get(0)?;
                        let project_id: Option<String> = row.get(1)?;
                        let name: String = row.get(2)?;
                        let content: String = row.get(3)?;
                        let tags: Option<String> = row.get(4)?;
                        let memory_type: String = row.get(5)?;
                        let importance: f64 = row.get(6)?;
                        let access_count: i64 = row.get(7)?;
                        let created_at: i64 = row.get(8)?;
                        let last_accessed_at: Option<i64> = row.get(9)?;
                        Ok((
                            id,
                            project_id,
                            name,
                            content,
                            tags,
                            memory_type,
                            importance,
                            access_count,
                            created_at,
                            last_accessed_at,
                        ))
                    },
                )?;

                for row in rows {
                    let (
                        id,
                        project_id,
                        name,
                        content,
                        tags,
                        memory_type,
                        importance,
                        access_count,
                        created_at,
                        last_accessed_at,
                    ) = row?;
                    let parsed_tags: Vec<String> = tags
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok())
                        .unwrap_or_default();
                    let meta_id = make_composite_id(alias, &id);
                    let agg_project_id =
                        project_id.as_deref().map(|pid| make_composite_id(alias, pid));
                    results.push(AggregatedMemory {
                        id,
                        project_id,
                        name,
                        content,
                        tags,
                        memory_type,
                        importance,
                        access_count,
                        created_at,
                        last_accessed_at,
                        meta_id,
                        source_db: db.path.clone(),
                        source_alias: alias.clone(),
                        agg_project_id,
                        parsed_tags,
                        effective_importance: importance,
                        is_legacy: false,
                    });
                }
            } else {
                let rows = stmt.query_map(
                    rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                    |row| {
                        let id: String = row.get(0)?;
                        let project_id: Option<String> = row.get(1)?;
                        let name: String = row.get(2)?;
                        let content: String = row.get(3)?;
                        let raw_importance: Option<i64> = row.get(4)?;
                        Ok((id, project_id, name, content, raw_importance))
                    },
                )?;

                for row in rows {
                    let (id, project_id, name, content, raw_importance) = row?;
                    let importance = normalize_memory_importance(raw_importance);
                    let memory_type = normalize_memory_type(None);
                    let access_count = normalize_memory_access_count(None);
                    let is_legacy = raw_importance.is_none();
                    let meta_id = make_composite_id(alias, &id);
                    let agg_project_id =
                        project_id.as_deref().map(|pid| make_composite_id(alias, pid));
                    results.push(AggregatedMemory {
                        id,
                        project_id,
                        name,
                        content,
                        tags: None,
                        memory_type,
                        importance,
                        access_count,
                        created_at: 0,
                        last_accessed_at: None,
                        meta_id,
                        source_db: db.path.clone(),
                        source_alias: alias.clone(),
                        agg_project_id,
                        parsed_tags: Vec::new(),
                        effective_importance: importance,
                        is_legacy,
                    });
                }
            }

            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 5. SEARCH MEMORIES (FTS5 with LIKE fallback)
// ============================================================

/// Attempt a full-text FTS5 search against the memory_fts virtual table.
/// Returns Ok(Some(rows)) on success, Ok(None) if FTS5 is unavailable or fails.
fn try_fts5_search(
    db: &crate::connection::DbConnection,
    alias: &str,
    filters: &MemorySearchFilters,
    local_project_id: Option<&str>,
) -> DbResult<Option<Vec<MemorySearchResult>>> {
    let mut results = Vec::new();

    let project_filter = if let Some(pid) = local_project_id {
        format!(" AND m.project_id = '{}'", pid.replace('\'', "''"))
    } else {
        String::new()
    };

    let sql = format!(
        "SELECT m.id, m.project_id, m.name, m.content, m.tags, m.memory_type, \
         m.importance, m.access_count, m.created_at, m.last_accessed_at, \
         -bm25(memory_fts) AS rank \
         FROM memory_fts \
         JOIN memories m ON memory_fts.rowid = m.rowid \
         WHERE memory_fts MATCH ?{project_filter} \
         ORDER BY rank DESC"
    );

    let query = filters.query.clone();
    let outcome: DbResult<()> = db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params![query], |row| {
            let id: String = row.get(0)?;
            let project_id: Option<String> = row.get(1)?;
            let name: String = row.get(2)?;
            let content: String = row.get(3)?;
            let tags: Option<String> = row.get(4)?;
            let memory_type: String = row.get(5)?;
            let importance: f64 = row.get(6)?;
            let access_count: i64 = row.get(7)?;
            let created_at: i64 = row.get(8)?;
            let last_accessed_at: Option<i64> = row.get(9)?;
            let rank: f64 = row.get(10)?;
            Ok((
                id, project_id, name, content, tags, memory_type,
                importance, access_count, created_at, last_accessed_at, rank,
            ))
        })?;

        for row in rows {
            let (id, project_id, name, content, tags, memory_type,
                 importance, access_count, created_at, last_accessed_at, rank) = row?;
            let parsed_tags: Vec<String> = tags
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = project_id.as_deref().map(|pid| make_composite_id(alias, pid));
            results.push(MemorySearchResult {
                memory: AggregatedMemory {
                    id,
                    project_id,
                    name,
                    content,
                    tags,
                    memory_type,
                    importance,
                    access_count,
                    created_at,
                    last_accessed_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.to_string(),
                    agg_project_id,
                    parsed_tags,
                    effective_importance: importance,
                    is_legacy: false,
                },
                rank,
                search_method: "fts5".to_string(),
            });
        }
        Ok(())
    });

    match outcome {
        Ok(()) => Ok(Some(results)),
        Err(_) => Ok(None), // FTS5 unavailable or query failed — signal fallback
    }
}

/// LIKE-based search fallback: matches name or content with '%query%'.
fn like_search(
    db: &crate::connection::DbConnection,
    alias: &str,
    filters: &MemorySearchFilters,
    local_project_id: Option<&str>,
    is_v2: bool,
) -> DbResult<Vec<MemorySearchResult>> {
    let mut results = Vec::new();
    let pattern = format!("%{}%", filters.query);

    if is_v2 {
        let has_memory_importance = db.with_conn(|conn| table_has_column(conn, "memories", "importance"))?;
        let mut conditions = vec!["(name LIKE ? OR content LIKE ?)".to_string()];
        let mut params: Vec<Box<dyn ToSql>> = vec![
            Box::new(pattern.clone()),
            Box::new(pattern.clone()),
        ];

        if let Some(pid) = local_project_id {
            conditions.push("project_id = ?".to_string());
            params.push(Box::new(pid.to_string()));
        }

        let where_clause = build_where(&conditions);
        let importance_expr = if has_memory_importance {
            "importance"
        } else {
            "0.5 AS importance"
        };
        let mut sql = format!(
            "SELECT id, project_id, name, content, tags, memory_type, {importance_expr}, \
             access_count, created_at, last_accessed_at FROM memories{where_clause}"
        );
        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let project_id: Option<String> = row.get(1)?;
                    let name: String = row.get(2)?;
                    let content: String = row.get(3)?;
                    let tags: Option<String> = row.get(4)?;
                    let memory_type: String = row.get(5)?;
                    let importance: f64 = row.get(6)?;
                    let access_count: i64 = row.get(7)?;
                    let created_at: i64 = row.get(8)?;
                    let last_accessed_at: Option<i64> = row.get(9)?;
                    Ok((id, project_id, name, content, tags, memory_type,
                        importance, access_count, created_at, last_accessed_at))
                },
            )?;

            for row in rows {
                let (id, project_id, name, content, tags, memory_type,
                     importance, access_count, created_at, last_accessed_at) = row?;
                let parsed_tags: Vec<String> = tags
                    .as_deref()
                    .and_then(|s| serde_json::from_str(s).ok())
                    .unwrap_or_default();
                let meta_id = make_composite_id(alias, &id);
                let agg_project_id = project_id.as_deref().map(|pid| make_composite_id(alias, pid));
                results.push(MemorySearchResult {
                    memory: AggregatedMemory {
                        id,
                        project_id,
                        name,
                        content,
                        tags,
                        memory_type,
                        importance,
                        access_count,
                        created_at,
                        last_accessed_at,
                        meta_id,
                        source_db: db.path.clone(),
                        source_alias: alias.to_string(),
                        agg_project_id,
                        parsed_tags,
                        effective_importance: importance,
                        is_legacy: false,
                    },
                    rank: 0.0,
                    search_method: "like".to_string(),
                });
            }
            Ok(())
        })?;
    } else {
        // V1: only id, project_id, name, content, importance (integer)
        let has_memory_importance = db.with_conn(|conn| table_has_column(conn, "memories", "importance"))?;
        let mut conditions = vec!["(name LIKE ? OR content LIKE ?)".to_string()];
        let mut params: Vec<Box<dyn ToSql>> = vec![
            Box::new(pattern.clone()),
            Box::new(pattern.clone()),
        ];

        if let Some(pid) = local_project_id {
            conditions.push("project_id = ?".to_string());
            params.push(Box::new(pid.to_string()));
        }

        let where_clause = build_where(&conditions);
        let importance_expr = if has_memory_importance {
            "importance"
        } else {
            "NULL AS importance"
        };
        let mut sql = format!(
            "SELECT id, project_id, name, content, {importance_expr} FROM memories{where_clause}"
        );
        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let project_id: Option<String> = row.get(1)?;
                    let name: String = row.get(2)?;
                    let content: String = row.get(3)?;
                    let raw_importance: Option<i64> = row.get(4)?;
                    Ok((id, project_id, name, content, raw_importance))
                },
            )?;

            for row in rows {
                let (id, project_id, name, content, raw_importance) = row?;
                let importance = normalize_memory_importance(raw_importance);
                let memory_type = normalize_memory_type(None);
                let access_count = normalize_memory_access_count(None);
                let is_legacy = raw_importance.is_none();
                let meta_id = make_composite_id(alias, &id);
                let agg_project_id = project_id.as_deref().map(|pid| make_composite_id(alias, pid));
                results.push(MemorySearchResult {
                    memory: AggregatedMemory {
                        id,
                        project_id,
                        name,
                        content,
                        tags: None,
                        memory_type,
                        importance,
                        access_count,
                        created_at: 0,
                        last_accessed_at: None,
                        meta_id,
                        source_db: db.path.clone(),
                        source_alias: alias.to_string(),
                        agg_project_id,
                        parsed_tags: Vec::new(),
                        effective_importance: importance,
                        is_legacy,
                    },
                    rank: 0.0,
                    search_method: "like".to_string(),
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

pub fn search_memories(
    pool: &ConnectionPool,
    filters: &MemorySearchFilters,
) -> DbResult<Vec<MemorySearchResult>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        // Resolve project_id filter to a local ID for this DB
        let local_project_id: Option<String> = if let Some(ref pid) = filters.project_id {
            match extract_local_id(pid, alias) {
                Some(local) => Some(local.to_string()),
                None => continue, // project not in this DB
            }
        } else {
            None
        };

        let is_v2 = db.schema_version == SchemaVersion::V2;

        // V2 DBs: try FTS5 first, fall back to LIKE on any error
        if is_v2 {
            match try_fts5_search(&db, alias, filters, local_project_id.as_deref())? {
                Some(mut fts_results) => {
                    // Apply limit after FTS5 (bm25 ordering already done in SQL)
                    if let Some(limit) = filters.limit {
                        fts_results.truncate(limit as usize);
                    }
                    results.extend(fts_results);
                    continue;
                }
                None => {
                    // FTS5 failed — fall through to LIKE
                }
            }
        }

        // V1 DBs and V2 FTS5 fallback: use LIKE search
        let like_results = like_search(&db, alias, filters, local_project_id.as_deref(), is_v2)?;
        results.extend(like_results);
    }

    // Sort all accumulated results by rank descending (FTS5 results rank > 0, LIKE results rank = 0)
    results.sort_by(|a, b| b.rank.partial_cmp(&a.rank).unwrap_or(std::cmp::Ordering::Equal));

    Ok(results)
}

// ============================================================
// 6. QUERY MEMORY ASSOCIATIONS
// ============================================================

pub fn query_memory_associations(
    pool: &ConnectionPool,
    filters: &MemoryAssociationFilters,
) -> DbResult<Vec<AggregatedMemoryAssociation>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        // Skip V1 databases — memory_associations table doesn't exist
        if db.schema_version != SchemaVersion::V2 {
            continue;
        }

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref mid) = filters.memory_id {
            if let Some(local_id) = extract_local_id(mid, alias) {
                conditions.push("(source_id = ? OR target_id = ?)".to_string());
                params.push(Box::new(local_id.to_string()));
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref relation) = filters.relation {
            conditions.push("relation = ?".to_string());
            params.push(Box::new(memory_relation_to_str(relation).to_string()));
        }

        let where_clause = build_where(&conditions);
        let mut sql = format!(
            "SELECT id, source_id, target_id, relation, created_at FROM memory_associations{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let source_id: String = row.get(1)?;
                    let target_id: String = row.get(2)?;
                    let relation_str: String = row.get(3)?;
                    let created_at: i64 = row.get(4)?;
                    Ok((id, source_id, target_id, relation_str, created_at))
                },
            )?;

            for row in rows {
                let (id, source_id, target_id, relation_str, created_at) = row?;
                let meta_id = make_composite_id(alias, &id);
                let source_memory_id = make_composite_id(alias, &source_id);
                let target_memory_id = make_composite_id(alias, &target_id);
                results.push(AggregatedMemoryAssociation {
                    id,
                    source_id,
                    target_id,
                    relation: parse_memory_relation(&relation_str),
                    created_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    source_memory_id,
                    target_memory_id,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 6. QUERY HANDOFFS
// ============================================================

pub fn query_handoffs(
    pool: &ConnectionPool,
    filters: &HandoffFilters,
) -> DbResult<Vec<AggregatedHandoff>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions.push("project_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref sid) = filters.session_id {
            if let Some(local_id) = extract_local_id(sid, alias) {
                conditions.push("session_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        let where_clause = build_where(&conditions);
        let mut sql = format!(
            "SELECT id, project_id, session_id, current_task, next_steps, blockers, files_modified, git_commit, created_at FROM handoffs{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let project_id: String = row.get(1)?;
                    let session_id: Option<String> = row.get(2)?;
                    let current_task: Option<String> = row.get(3)?;
                    let next_steps: Option<String> = row.get(4)?;
                    let blockers: Option<String> = row.get(5)?;
                    let files_modified: Option<String> = row.get(6)?;
                    let git_commit: Option<String> = row.get(7)?;
                    let created_at: i64 = row.get(8)?;
                    Ok((
                        id,
                        project_id,
                        session_id,
                        current_task,
                        next_steps,
                        blockers,
                        files_modified,
                        git_commit,
                        created_at,
                    ))
                },
            )?;

            for row in rows {
                    let (
                        id,
                        project_id,
                        session_id,
                        current_task,
                        next_steps,
                        blockers,
                        files_modified,
                        git_commit,
                        created_at,
                    ) = row?;
                    let Some(session_id) = session_id else {
                        continue;
                    };
                    let meta_id = make_composite_id(alias, &id);
                    let agg_project_id = make_composite_id(alias, &project_id);
                    let agg_session_id = make_composite_id(alias, &session_id);
                results.push(AggregatedHandoff {
                    id,
                    project_id,
                    session_id,
                    current_task,
                    next_steps,
                    blockers,
                    files_modified,
                    git_commit,
                    created_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    agg_project_id,
                    agg_session_id,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 7. QUERY COMMITS
// ============================================================

pub fn query_commits(
    pool: &ConnectionPool,
    filters: &CommitFilters,
) -> DbResult<Vec<AggregatedCommit>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions
                    .push("feature_id IN (SELECT id FROM features WHERE project_id = ?)".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref fid) = filters.feature_id {
            if let Some(local_id) = extract_local_id(fid, alias) {
                conditions.push("feature_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref sid) = filters.session_id {
            if let Some(local_id) = extract_local_id(sid, alias) {
                conditions.push("session_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        let where_clause = build_where(&conditions);
        let mut sql = format!(
            "SELECT id, feature_id, session_id, commit_hash, message, files_changed, created_at FROM commits{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let feature_id: String = row.get(1)?;
                    let session_id: Option<String> = row.get(2)?;
                    let commit_hash: String = row.get(3)?;
                    let message: Option<String> = row.get(4)?;
                    let files_changed: Option<String> = row.get(5)?;
                    let created_at: i64 = row.get(6)?;
                    Ok((
                        id,
                        feature_id,
                        session_id,
                        commit_hash,
                        message,
                        files_changed,
                        created_at,
                    ))
                },
            )?;

            for row in rows {
                let (
                    id,
                    feature_id,
                    session_id,
                    commit_hash,
                    message,
                    files_changed,
                    created_at,
                ) =
                    row?;
                let Some(session_id) = session_id else {
                    continue;
                };
                let meta_id = make_composite_id(alias, &id);
                let agg_feature_id = make_composite_id(alias, &feature_id);
                let agg_session_id = make_composite_id(alias, &session_id);
                results.push(AggregatedCommit {
                    id,
                    feature_id,
                    session_id,
                    commit_hash,
                    message,
                    files_changed,
                    created_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    agg_feature_id,
                    agg_session_id,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 8. QUERY FEATURE ERRORS
// ============================================================

pub fn query_feature_errors(
    pool: &ConnectionPool,
    filters: &FeatureErrorFilters,
) -> DbResult<Vec<AggregatedFeatureError>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions
                    .push("feature_id IN (SELECT id FROM features WHERE project_id = ?)".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref fid) = filters.feature_id {
            if let Some(local_id) = extract_local_id(fid, alias) {
                conditions.push("feature_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref sid) = filters.session_id {
            if let Some(local_id) = extract_local_id(sid, alias) {
                conditions.push("session_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        if let Some(ref et) = filters.error_type {
            conditions.push("error_type = ?".to_string());
            params.push(Box::new(error_type_to_str(et).to_string()));
        }

        let where_clause = build_where(&conditions);
        let mut sql = format!(
            "SELECT id, feature_id, session_id, error, error_type, stack_trace, attempt_number, created_at FROM feature_errors{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let feature_id: String = row.get(1)?;
                    let session_id: Option<String> = row.get(2)?;
                    let error: String = row.get(3)?;
                    let error_type_str: String = row.get(4)?;
                    let stack_trace: Option<String> = row.get(5)?;
                    let attempt_number: i64 = row.get(6)?;
                    let created_at: i64 = row.get(7)?;
                    Ok((
                        id,
                        feature_id,
                        session_id,
                        error,
                        error_type_str,
                        stack_trace,
                        attempt_number,
                        created_at,
                    ))
                },
            )?;

            for row in rows {
                    let (
                        id,
                        feature_id,
                        session_id,
                        error,
                        error_type_str,
                        stack_trace,
                        attempt_number,
                        created_at,
                    ) = row?;
                    let Some(session_id) = session_id else {
                        continue;
                    };
                    let meta_id = make_composite_id(alias, &id);
                    let agg_feature_id = make_composite_id(alias, &feature_id);
                    let agg_session_id = make_composite_id(alias, &session_id);
                results.push(AggregatedFeatureError {
                    id,
                    feature_id,
                    session_id,
                    error,
                    error_type: parse_error_type(&error_type_str),
                    stack_trace,
                    attempt_number,
                    created_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    agg_feature_id,
                    agg_session_id,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 9. QUERY QUALITY REFLECTIONS
// ============================================================

pub fn query_quality_reflections(
    pool: &ConnectionPool,
    filters: &QualityFilters,
) -> DbResult<Vec<AggregatedQualityReflection>> {
    let mut results = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn ToSql>> = Vec::new();

        if let Some(ref pid) = filters.project_id {
            if let Some(local_id) = extract_local_id(pid, alias) {
                conditions.push("project_id = ?".to_string());
                params.push(Box::new(local_id.to_string()));
            } else {
                continue;
            }
        }

        // include_resolved defaults to false (exclude resolved unless requested)
        let include_resolved = filters.include_resolved.unwrap_or(false);
        if !include_resolved {
            conditions.push("resolved = 0".to_string());
        }

        if let Some(ref rt) = filters.reflection_type {
            conditions.push("reflection_type = ?".to_string());
            params.push(Box::new(reflection_type_to_str(rt).to_string()));
        }

        let where_clause = build_where(&conditions);
        let mut sql = format!(
            "SELECT id, project_id, feature_id, session_id, handoff_id, reflection_type, shortcuts_taken, tests_skipped, tests_removed, known_limitations, deferred_work, technical_debt, resolved, resolved_at, resolved_notes, created_at FROM quality_reflections{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
        }

        db.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
                |row| {
                    let id: String = row.get(0)?;
                    let project_id: String = row.get(1)?;
                    let feature_id: Option<String> = row.get(2)?;
                    let session_id: Option<String> = row.get(3)?;
                    let handoff_id: Option<String> = row.get(4)?;
                    let reflection_type_str: String = row.get(5)?;
                    let shortcuts_taken: Option<String> = row.get(6)?;
                    let tests_skipped: Option<String> = row.get(7)?;
                    let tests_removed: Option<String> = row.get(8)?;
                    let known_limitations: Option<String> = row.get(9)?;
                    let deferred_work: Option<String> = row.get(10)?;
                    let technical_debt: Option<String> = row.get(11)?;
                    let resolved: i64 = row.get(12)?;
                    let resolved_at: Option<i64> = row.get(13)?;
                    let resolved_notes: Option<String> = row.get(14)?;
                    let created_at: i64 = row.get(15)?;
                    Ok((
                        id,
                        project_id,
                        feature_id,
                        session_id,
                        handoff_id,
                        reflection_type_str,
                        shortcuts_taken,
                        tests_skipped,
                        tests_removed,
                        known_limitations,
                        deferred_work,
                        technical_debt,
                        resolved,
                        resolved_at,
                        resolved_notes,
                        created_at,
                    ))
                },
            )?;

            for row in rows {
                let (
                    id,
                    project_id,
                    feature_id,
                    session_id,
                    handoff_id,
                    reflection_type_str,
                    shortcuts_taken,
                    tests_skipped,
                    tests_removed,
                    known_limitations,
                    deferred_work,
                    technical_debt,
                    resolved,
                    resolved_at,
                    resolved_notes,
                    created_at,
                ) = row?;
                let meta_id = make_composite_id(alias, &id);
                let agg_project_id = make_composite_id(alias, &project_id);
                let agg_feature_id =
                    feature_id.as_deref().map(|fid| make_composite_id(alias, fid));
                let agg_session_id =
                    session_id.as_deref().map(|sid| make_composite_id(alias, sid));
                results.push(AggregatedQualityReflection {
                    id,
                    project_id,
                    feature_id,
                    session_id,
                    handoff_id,
                    reflection_type: parse_reflection_type(&reflection_type_str),
                    shortcuts_taken,
                    tests_skipped,
                    tests_removed,
                    known_limitations,
                    deferred_work,
                    technical_debt,
                    resolved,
                    resolved_at,
                    resolved_notes,
                    created_at,
                    meta_id,
                    source_db: db.path.clone(),
                    source_alias: alias.clone(),
                    agg_project_id,
                    agg_feature_id,
                    agg_session_id,
                });
            }
            Ok(())
        })?;
    }

    Ok(results)
}

// ============================================================
// 10. QUERY STATS
// ============================================================

pub fn query_stats(pool: &ConnectionPool) -> DbResult<DashboardStats> {
    let databases = pool.get_active_databases();
    let database_count = databases.len() as i64;

    let mut total_projects: i64 = 0;
    let mut total_features: i64 = 0;
    let mut features_by_status: HashMap<String, i64> = HashMap::new();
    let mut total_sessions: i64 = 0;
    let mut active_sessions: i64 = 0;
    let mut total_memories: i64 = 0;
    let mut memories_by_type: HashMap<String, i64> = HashMap::new();
    let mut total_associations: i64 = 0;
    let mut importance_sum: f64 = 0.0;
    let mut importance_count: i64 = 0;
    let mut unresolved_issues: i64 = 0;

    for db in databases {
        let is_v2 = db.schema_version == SchemaVersion::V2;

        db.with_conn(|conn| {
            // Total projects
            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))?;
            total_projects += count;

            // Total features
            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM features", [], |row| row.get(0))?;
            total_features += count;

            // Features by status
            {
                let mut stmt =
                    conn.prepare("SELECT status, COUNT(*) FROM features GROUP BY status")?;
                let rows = stmt.query_map([], |row| {
                    let status: String = row.get(0)?;
                    let cnt: i64 = row.get(1)?;
                    Ok((status, cnt))
                })?;
                for row in rows {
                    let (status, cnt) = row?;
                    *features_by_status.entry(status).or_insert(0) += cnt;
                }
            }

            // Total sessions
            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))?;
            total_sessions += count;

            // Active sessions
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM sessions WHERE status = 'active'",
                [],
                |row| row.get(0),
            )?;
            active_sessions += count;

            // Total memories
            let db_memory_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM memories", [], |row| row.get(0))?;
            total_memories += db_memory_count;

            if is_v2 {
                let has_memory_type = table_has_column(conn, "memories", "memory_type")?;
                let has_memory_importance = table_has_column(conn, "memories", "importance")?;

                // Memories by type (V2)
                if has_memory_type {
                    let mut stmt = conn
                        .prepare("SELECT memory_type, COUNT(*) FROM memories GROUP BY memory_type")?;
                    let rows = stmt.query_map([], |row| {
                        let mt: String = row.get(0)?;
                        let cnt: i64 = row.get(1)?;
                        Ok((mt, cnt))
                    })?;
                    for row in rows {
                        let (mt, cnt) = row?;
                        *memories_by_type.entry(mt).or_insert(0) += cnt;
                    }
                } else {
                    *memories_by_type.entry("general".to_string()).or_insert(0) += db_memory_count;
                }

                // Importance stats (V2)
                if has_memory_importance {
                    let (cnt, sum): (i64, f64) = conn.query_row(
                        "SELECT COUNT(*), COALESCE(SUM(importance), 0.0) FROM memories",
                        [],
                        |row| {
                            let cnt: i64 = row.get(0)?;
                            let sum: f64 = row.get(1)?;
                            Ok((cnt, sum))
                        },
                    )?;
                    importance_count += cnt;
                    importance_sum += sum;
                } else {
                    importance_count += db_memory_count;
                    importance_sum += db_memory_count as f64 * 0.5;
                }

                // Memory associations (V2)
                let count: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM memory_associations",
                    [],
                    |row| row.get(0),
                )?;
                total_associations += count;
            } else {
                // V1: all memories fall under "general"
                *memories_by_type.entry("general".to_string()).or_insert(0) += db_memory_count;

                // V1: importance stored as integer (0-10), normalize by /10.0; NULL treated as 0.5
                let has_memory_importance = table_has_column(conn, "memories", "importance")?;
                importance_count += db_memory_count;
                if has_memory_importance {
                    let mut stmt = conn.prepare(
                        "SELECT COUNT(importance), COALESCE(SUM(importance), 0) FROM memories",
                    )?;
                    let (cnt, raw_sum): (i64, i64) = stmt.query_row([], |row| {
                        let cnt: i64 = row.get(0)?;
                        let sum: i64 = row.get(1)?;
                        Ok((cnt, sum))
                    })?;
                    // Memories with NULL importance are legacy — treat as 0.5 each
                    let null_count = db_memory_count - cnt;
                    importance_sum += raw_sum as f64 / 10.0 + null_count as f64 * 0.5;
                } else {
                    importance_sum += db_memory_count as f64 * 0.5;
                }
            }

            // Unresolved quality issues
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM quality_reflections WHERE resolved = 0",
                [],
                |row| row.get(0),
            )?;
            unresolved_issues += count;

            Ok(())
        })?;
    }

    let avg_importance = if importance_count > 0 {
        importance_sum / importance_count as f64
    } else {
        0.0
    };

    Ok(DashboardStats {
        total_projects,
        total_features,
        features_by_status,
        total_sessions,
        active_sessions,
        total_memories,
        memories_by_type,
        total_associations,
        avg_importance,
        unresolved_issues,
        database_count,
    })
}

// ============================================================
// 11. GLOBAL SEARCH
// ============================================================

/// Search projects by name or workspace_path using LIKE.
fn search_projects_in_db(
    db: &crate::connection::DbConnection,
    alias: &str,
    query: &str,
    limit: i64,
) -> DbResult<Vec<GlobalSearchResult>> {
    let pattern = format!("%{query}%");
    let sql = format!(
        "SELECT id, name, project_type, workspace_path, depends_on, ready_threshold, created_at \
         FROM projects \
         WHERE name LIKE ? OR workspace_path LIKE ? \
         LIMIT {limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params![pattern, pattern], |row| {
            let id: String = row.get(0)?;
            let name: String = row.get(1)?;
            let project_type: String = row.get(2)?;
            let workspace_path: Option<String> = row.get(3)?;
            let depends_on: Option<String> = row.get(4)?;
            let ready_threshold: i64 = row.get(5)?;
            let created_at: i64 = row.get(6)?;
            Ok((id, name, project_type, workspace_path, depends_on, ready_threshold, created_at))
        })?;

        for row in rows {
            let (id, name, project_type, workspace_path, depends_on, ready_threshold, created_at) =
                row?;
            let meta_id = make_composite_id(alias, &id);
            let display_name = format!("{name} ({alias})");
            let agg = AggregatedProject {
                id,
                name,
                project_type,
                workspace_path,
                depends_on,
                ready_threshold,
                created_at,
                meta_id: meta_id.clone(),
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                display_name,
            };
            let entity = serde_json::to_value(&agg).unwrap_or(serde_json::Value::Null);
            results.push(GlobalSearchResult {
                entity_kind: ENTITY_KIND_PROJECT.to_string(),
                rank: 0.0,
                search_method: "like".to_string(),
                id: meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                entity,
            });
        }
        Ok(())
    })?;

    Ok(results)
}

/// Search features by description or category using LIKE.
fn search_features_in_db(
    db: &crate::connection::DbConnection,
    alias: &str,
    query: &str,
    limit: i64,
) -> DbResult<Vec<GlobalSearchResult>> {
    let pattern = format!("%{query}%");

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let archive_reason_expr = if table_has_column(conn, "features", "archive_reason")? {
            "archive_reason"
        } else {
            "NULL AS archive_reason"
        };
        let sql = format!(
            "SELECT id, project_id, category, phase, description, steps, depends_on, status, \
             priority, attempt_count, last_error, updated_at, session_id, commit_hash, {archive_reason_expr} \
             FROM features \
             WHERE description LIKE ? OR category LIKE ? \
             LIMIT {limit}"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params![pattern, pattern], |row| {
            let id: String = row.get(0)?;
            let project_id: String = row.get(1)?;
            let category: String = row.get(2)?;
            let phase: i64 = row.get(3)?;
            let description: String = row.get(4)?;
            let steps: Option<String> = row.get(5)?;
            let depends_on: Option<String> = row.get(6)?;
            let status_str: String = row.get(7)?;
            let priority: i64 = row.get(8)?;
            let attempt_count: i64 = row.get(9)?;
            let last_error: Option<String> = row.get(10)?;
            let updated_at: Option<i64> = row.get(11)?;
            let session_id: Option<String> = row.get(12)?;
            let commit_hash: Option<String> = row.get(13)?;
            let archive_reason: Option<String> = row.get(14)?;
            Ok((
                id, project_id, category, phase, description, steps, depends_on, status_str,
                priority, attempt_count, last_error, updated_at, session_id, commit_hash,
                archive_reason,
            ))
        })?;

        for row in rows {
            let (
                id, project_id, category, phase, description, steps, depends_on, status_str,
                priority, attempt_count, last_error, updated_at, session_id, commit_hash,
                archive_reason,
            ) = row?;
            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = make_composite_id(alias, &project_id);
            let agg = AggregatedFeature {
                id,
                project_id,
                category,
                phase,
                description,
                steps,
                depends_on,
                status: parse_feature_status(&status_str),
                priority,
                attempt_count,
                last_error,
                updated_at,
                session_id,
                commit_hash,
                archive_reason,
                meta_id: meta_id.clone(),
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_project_id,
            };
            let entity = serde_json::to_value(&agg).unwrap_or(serde_json::Value::Null);
            results.push(GlobalSearchResult {
                entity_kind: ENTITY_KIND_FEATURE.to_string(),
                rank: 0.0,
                search_method: "like".to_string(),
                id: meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                entity,
            });
        }
        Ok(())
    })?;

    Ok(results)
}

/// Search sessions by progress_notes using LIKE.
fn search_sessions_in_db(
    db: &crate::connection::DbConnection,
    alias: &str,
    query: &str,
    limit: i64,
) -> DbResult<Vec<GlobalSearchResult>> {
    let pattern = format!("%{query}%");
    let now = now_secs();
    let sql = format!(
        "SELECT id, project_id, session_number, status, is_initializer, started_at, \
         completed_at, progress_notes \
         FROM sessions \
         WHERE progress_notes LIKE ? \
         LIMIT {limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params![pattern], |row| {
            let id: String = row.get(0)?;
            let project_id: String = row.get(1)?;
            let session_number: i64 = row.get(2)?;
            let status_str: String = row.get(3)?;
            let is_initializer: i64 = row.get(4)?;
            let started_at: Option<i64> = row.get(5)?;
            let completed_at: Option<i64> = row.get(6)?;
            let progress_notes: Option<String> = row.get(7)?;
            Ok((
                id, project_id, session_number, status_str, is_initializer, started_at,
                completed_at, progress_notes,
            ))
        })?;

        for row in rows {
            let (
                id, project_id, session_number, status_str, is_initializer, started_at,
                completed_at, progress_notes,
            ) = row?;
            let status = parse_session_status(&status_str);
            let session_for_status = conductor_core::Session {
                id: id.clone(),
                project_id: project_id.clone(),
                session_number,
                status: status.clone(),
                is_initializer,
                started_at,
                completed_at,
                progress_notes: progress_notes.clone(),
            };
            let effective = get_effective_session_status(&session_for_status, now);
            let display_status = if effective != status { Some(effective) } else { None };

            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = make_composite_id(alias, &project_id);
            let agg = AggregatedSession {
                id,
                project_id,
                session_number,
                status,
                is_initializer,
                started_at,
                completed_at,
                progress_notes,
                meta_id: meta_id.clone(),
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_project_id,
                display_status,
            };
            let entity = serde_json::to_value(&agg).unwrap_or(serde_json::Value::Null);
            results.push(GlobalSearchResult {
                entity_kind: ENTITY_KIND_SESSION.to_string(),
                rank: 0.0,
                search_method: "like".to_string(),
                id: meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                entity,
            });
        }
        Ok(())
    })?;

    Ok(results)
}

/// Search feature_errors by error or stack_trace using LIKE.
fn search_errors_in_db(
    db: &crate::connection::DbConnection,
    alias: &str,
    query: &str,
    limit: i64,
) -> DbResult<Vec<GlobalSearchResult>> {
    let pattern = format!("%{query}%");
    let sql = format!(
        "SELECT id, feature_id, session_id, error, error_type, stack_trace, attempt_number, \
         created_at \
         FROM feature_errors \
         WHERE error LIKE ? OR stack_trace LIKE ? \
         LIMIT {limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params![pattern, pattern], |row| {
            let id: String = row.get(0)?;
            let feature_id: String = row.get(1)?;
            let session_id: Option<String> = row.get(2)?;
            let error: String = row.get(3)?;
            let error_type_str: String = row.get(4)?;
            let stack_trace: Option<String> = row.get(5)?;
            let attempt_number: i64 = row.get(6)?;
            let created_at: i64 = row.get(7)?;
            Ok((
                id, feature_id, session_id, error, error_type_str, stack_trace, attempt_number,
                created_at,
            ))
        })?;

        for row in rows {
            let (
                id, feature_id, session_id, error, error_type_str, stack_trace, attempt_number,
                created_at,
            ) = row?;
            let Some(session_id) = session_id else {
                continue;
            };
            let meta_id = make_composite_id(alias, &id);
            let agg_feature_id = make_composite_id(alias, &feature_id);
            let agg_session_id = make_composite_id(alias, &session_id);
            let agg = AggregatedFeatureError {
                id,
                feature_id,
                session_id,
                error,
                error_type: parse_error_type(&error_type_str),
                stack_trace,
                attempt_number,
                created_at,
                meta_id: meta_id.clone(),
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_feature_id,
                agg_session_id,
            };
            let entity = serde_json::to_value(&agg).unwrap_or(serde_json::Value::Null);
            results.push(GlobalSearchResult {
                entity_kind: ENTITY_KIND_ERROR.to_string(),
                rank: 0.0,
                search_method: "like".to_string(),
                id: meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                entity,
            });
        }
        Ok(())
    })?;

    Ok(results)
}

/// Cross-entity global search across projects, features, memories, sessions, and errors.
/// Returns results sorted by rank descending (FTS5 memories rank > 0, all others rank = 0.0).
pub fn search_global(
    pool: &ConnectionPool,
    filters: &GlobalSearchFilters,
) -> DbResult<Vec<GlobalSearchResult>> {
    // Early-return on empty query
    if filters.query.trim().is_empty() {
        return Ok(Vec::new());
    }

    let per_entity_limit = filters.per_entity_limit.unwrap_or(10);

    // Determine which entity kinds to search
    let search_all = filters
        .entity_kinds
        .as_ref()
        .map(|v| v.is_empty())
        .unwrap_or(true);

    let wants_kind = |kind: &str| -> bool {
        if search_all {
            return true;
        }
        filters
            .entity_kinds
            .as_ref()
            .map(|v| v.iter().any(|k| k == kind))
            .unwrap_or(true)
    };

    let mut results: Vec<GlobalSearchResult> = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        // Projects
        if wants_kind(ENTITY_KIND_PROJECT) {
            let items = search_projects_in_db(&db, alias, &filters.query, per_entity_limit)?;
            results.extend(items);
        }

        // Features
        if wants_kind(ENTITY_KIND_FEATURE) {
            let items = search_features_in_db(&db, alias, &filters.query, per_entity_limit)?;
            results.extend(items);
        }

        // Sessions
        if wants_kind(ENTITY_KIND_SESSION) {
            let items = search_sessions_in_db(&db, alias, &filters.query, per_entity_limit)?;
            results.extend(items);
        }

        // Errors
        if wants_kind(ENTITY_KIND_ERROR) {
            let items = search_errors_in_db(&db, alias, &filters.query, per_entity_limit)?;
            results.extend(items);
        }

        // Memories — delegate to existing FTS5/LIKE helpers
        if wants_kind(ENTITY_KIND_MEMORY) {
            let mem_filters = MemorySearchFilters {
                query: filters.query.clone(),
                source_alias: Some(alias.clone()),
                project_id: None,
                limit: Some(per_entity_limit),
            };
            let is_v2 = db.schema_version == SchemaVersion::V2;

            let mem_results: Vec<MemorySearchResult> = if is_v2 {
                match try_fts5_search(&db, alias, &mem_filters, None)? {
                    Some(mut fts_results) => {
                        fts_results.truncate(per_entity_limit as usize);
                        fts_results
                    }
                    None => like_search(&db, alias, &mem_filters, None, true)?,
                }
            } else {
                like_search(&db, alias, &mem_filters, None, false)?
            };

            for mr in mem_results {
                let id = mr.memory.meta_id.clone();
                let source_db = mr.memory.source_db.clone();
                let source_alias = mr.memory.source_alias.clone();
                let rank = mr.rank;
                let search_method = mr.search_method.clone();
                let entity = serde_json::to_value(&mr.memory).unwrap_or(serde_json::Value::Null);
                results.push(GlobalSearchResult {
                    entity_kind: ENTITY_KIND_MEMORY.to_string(),
                    rank,
                    search_method,
                    id,
                    source_db,
                    source_alias,
                    entity,
                });
            }
        }
    }

    // Sort by rank descending (FTS5 memory results have rank > 0)
    results.sort_by(|a, b| b.rank.partial_cmp(&a.rank).unwrap_or(std::cmp::Ordering::Equal));

    Ok(results)
}

// ============================================================
// 12. ACTIVITY FEED (cursor-based, multi-entity merge sort)
// ============================================================

const ACTIVITY_FEED_DEFAULT_LIMIT: i64 = 20;
const ACTIVITY_FEED_MAX_LIMIT: i64 = 1000;

/// Collect commits for the activity feed from a single database.
/// Returns up to `fetch_limit` rows, applying cursor WHERE when provided.
fn collect_commits_for_feed(
    db: &crate::connection::DbConnection,
    alias: &str,
    cursor_ts: Option<i64>,
    cursor_meta_id: Option<&str>,
    fetch_limit: i64,
    local_project_id: Option<&str>,
) -> DbResult<Vec<ActivityItem>> {
    // V1 DBs don't have commits table — return empty
    if db.schema_version != SchemaVersion::V2 {
        return Ok(Vec::new());
    }

    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(pid) = local_project_id {
        conditions.push(
            "feature_id IN (SELECT id FROM features WHERE project_id = ?)".to_string(),
        );
        params.push(Box::new(pid.to_string()));
    }

    if let (Some(ts), Some(mid)) = (cursor_ts, cursor_meta_id) {
        // Keyset: (created_at < ts) OR (created_at = ts AND id > local_id_part)
        // We store meta_id as alias:id, extract local id from cursor meta_id
        let local_cursor_id = mid.split_once(':').map(|(_, id)| id).unwrap_or(mid);
        conditions.push(
            "(created_at < ? OR (created_at = ? AND id > ?))".to_string(),
        );
        params.push(Box::new(ts));
        params.push(Box::new(ts));
        params.push(Box::new(local_cursor_id.to_string()));
    }

    let where_clause = build_where(&conditions);
    let sql = format!(
        "SELECT id, feature_id, session_id, commit_hash, message, files_changed, created_at \
         FROM commits{where_clause} \
         ORDER BY created_at DESC, id ASC \
         LIMIT {fetch_limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            |row| {
                let id: String = row.get(0)?;
                let feature_id: String = row.get(1)?;
                let session_id: Option<String> = row.get(2)?;
                let commit_hash: String = row.get(3)?;
                let message: Option<String> = row.get(4)?;
                let files_changed: Option<String> = row.get(5)?;
                let created_at: i64 = row.get(6)?;
                Ok((id, feature_id, session_id, commit_hash, message, files_changed, created_at))
            },
        )?;
        for row in rows {
            let (
                id,
                feature_id,
                session_id,
                commit_hash,
                message,
                files_changed,
                created_at,
            ) =
                row?;
            let Some(session_id) = session_id else {
                continue;
            };
            let meta_id = make_composite_id(alias, &id);
            let agg_feature_id = make_composite_id(alias, &feature_id);
            let agg_session_id = make_composite_id(alias, &session_id);
            results.push(ActivityItem::Commit(AggregatedCommit {
                id,
                feature_id,
                session_id,
                commit_hash,
                message,
                files_changed,
                created_at,
                meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_feature_id,
                agg_session_id,
            }));
        }
        Ok(())
    })?;
    Ok(results)
}

/// Collect handoffs for the activity feed from a single database.
fn collect_handoffs_for_feed(
    db: &crate::connection::DbConnection,
    alias: &str,
    cursor_ts: Option<i64>,
    cursor_meta_id: Option<&str>,
    fetch_limit: i64,
    local_project_id: Option<&str>,
) -> DbResult<Vec<ActivityItem>> {
    // V1 DBs don't have the handoffs table in the same schema — skip on error
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(pid) = local_project_id {
        conditions.push("project_id = ?".to_string());
        params.push(Box::new(pid.to_string()));
    }

    if let (Some(ts), Some(mid)) = (cursor_ts, cursor_meta_id) {
        let local_cursor_id = mid.split_once(':').map(|(_, id)| id).unwrap_or(mid);
        conditions.push(
            "(created_at < ? OR (created_at = ? AND id > ?))".to_string(),
        );
        params.push(Box::new(ts));
        params.push(Box::new(ts));
        params.push(Box::new(local_cursor_id.to_string()));
    }

    let where_clause = build_where(&conditions);
    let sql = format!(
        "SELECT id, project_id, session_id, current_task, next_steps, blockers, \
         files_modified, git_commit, created_at \
         FROM handoffs{where_clause} \
         ORDER BY created_at DESC, id ASC \
         LIMIT {fetch_limit}"
    );

    let mut results = Vec::new();
    let outcome = db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            |row| {
                let id: String = row.get(0)?;
                let project_id: String = row.get(1)?;
                let session_id: Option<String> = row.get(2)?;
                let current_task: Option<String> = row.get(3)?;
                let next_steps: Option<String> = row.get(4)?;
                let blockers: Option<String> = row.get(5)?;
                let files_modified: Option<String> = row.get(6)?;
                let git_commit: Option<String> = row.get(7)?;
                let created_at: i64 = row.get(8)?;
                Ok((
                    id, project_id, session_id, current_task, next_steps, blockers,
                    files_modified, git_commit, created_at,
                ))
            },
        )?;
        for row in rows {
            let (
                id, project_id, session_id, current_task, next_steps, blockers,
                files_modified, git_commit, created_at,
            ) = row?;
            let Some(session_id) = session_id else {
                continue;
            };
            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = make_composite_id(alias, &project_id);
            let agg_session_id = make_composite_id(alias, &session_id);
            results.push(ActivityItem::Handoff(AggregatedHandoff {
                id,
                project_id,
                session_id,
                current_task,
                next_steps,
                blockers,
                files_modified,
                git_commit,
                created_at,
                meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_project_id,
                agg_session_id,
            }));
        }
        Ok(())
    });
    // Silently ignore errors (e.g. V1 DBs without handoffs table)
    let _ = outcome;
    Ok(results)
}

/// Collect feature errors for the activity feed from a single database.
fn collect_feature_errors_for_feed(
    db: &crate::connection::DbConnection,
    alias: &str,
    cursor_ts: Option<i64>,
    cursor_meta_id: Option<&str>,
    fetch_limit: i64,
    local_project_id: Option<&str>,
) -> DbResult<Vec<ActivityItem>> {
    if db.schema_version != SchemaVersion::V2 {
        return Ok(Vec::new());
    }

    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(pid) = local_project_id {
        conditions.push(
            "feature_id IN (SELECT id FROM features WHERE project_id = ?)".to_string(),
        );
        params.push(Box::new(pid.to_string()));
    }

    if let (Some(ts), Some(mid)) = (cursor_ts, cursor_meta_id) {
        let local_cursor_id = mid.split_once(':').map(|(_, id)| id).unwrap_or(mid);
        conditions.push(
            "(created_at < ? OR (created_at = ? AND id > ?))".to_string(),
        );
        params.push(Box::new(ts));
        params.push(Box::new(ts));
        params.push(Box::new(local_cursor_id.to_string()));
    }

    let where_clause = build_where(&conditions);
    let sql = format!(
        "SELECT id, feature_id, session_id, error, error_type, stack_trace, attempt_number, \
         created_at \
         FROM feature_errors{where_clause} \
         ORDER BY created_at DESC, id ASC \
         LIMIT {fetch_limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            |row| {
                let id: String = row.get(0)?;
                let feature_id: String = row.get(1)?;
                let session_id: Option<String> = row.get(2)?;
                let error: String = row.get(3)?;
                let error_type_str: String = row.get(4)?;
                let stack_trace: Option<String> = row.get(5)?;
                let attempt_number: i64 = row.get(6)?;
                let created_at: i64 = row.get(7)?;
                Ok((
                    id, feature_id, session_id, error, error_type_str, stack_trace,
                    attempt_number, created_at,
                ))
            },
        )?;
        for row in rows {
            let (
                id, feature_id, session_id, error, error_type_str, stack_trace,
                attempt_number, created_at,
            ) = row?;
            let Some(session_id) = session_id else {
                continue;
            };
            let meta_id = make_composite_id(alias, &id);
            let agg_feature_id = make_composite_id(alias, &feature_id);
            let agg_session_id = make_composite_id(alias, &session_id);
            results.push(ActivityItem::FeatureError(AggregatedFeatureError {
                id,
                feature_id,
                session_id,
                error,
                error_type: parse_error_type(&error_type_str),
                stack_trace,
                attempt_number,
                created_at,
                meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_feature_id,
                agg_session_id,
            }));
        }
        Ok(())
    })?;
    Ok(results)
}

/// Collect quality reflections for the activity feed from a single database.
fn collect_quality_reflections_for_feed(
    db: &crate::connection::DbConnection,
    alias: &str,
    cursor_ts: Option<i64>,
    cursor_meta_id: Option<&str>,
    fetch_limit: i64,
    local_project_id: Option<&str>,
) -> DbResult<Vec<ActivityItem>> {
    if db.schema_version != SchemaVersion::V2 {
        return Ok(Vec::new());
    }

    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(pid) = local_project_id {
        conditions.push("project_id = ?".to_string());
        params.push(Box::new(pid.to_string()));
    }

    if let (Some(ts), Some(mid)) = (cursor_ts, cursor_meta_id) {
        let local_cursor_id = mid.split_once(':').map(|(_, id)| id).unwrap_or(mid);
        conditions.push(
            "(created_at < ? OR (created_at = ? AND id > ?))".to_string(),
        );
        params.push(Box::new(ts));
        params.push(Box::new(ts));
        params.push(Box::new(local_cursor_id.to_string()));
    }

    let where_clause = build_where(&conditions);
    let sql = format!(
        "SELECT id, project_id, feature_id, session_id, handoff_id, reflection_type, \
         shortcuts_taken, tests_skipped, tests_removed, known_limitations, deferred_work, \
         technical_debt, resolved, resolved_at, resolved_notes, created_at \
         FROM quality_reflections{where_clause} \
         ORDER BY created_at DESC, id ASC \
         LIMIT {fetch_limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            |row| {
                let id: String = row.get(0)?;
                let project_id: String = row.get(1)?;
                let feature_id: Option<String> = row.get(2)?;
                let session_id: Option<String> = row.get(3)?;
                let handoff_id: Option<String> = row.get(4)?;
                let reflection_type_str: String = row.get(5)?;
                let shortcuts_taken: Option<String> = row.get(6)?;
                let tests_skipped: Option<String> = row.get(7)?;
                let tests_removed: Option<String> = row.get(8)?;
                let known_limitations: Option<String> = row.get(9)?;
                let deferred_work: Option<String> = row.get(10)?;
                let technical_debt: Option<String> = row.get(11)?;
                let resolved: i64 = row.get(12)?;
                let resolved_at: Option<i64> = row.get(13)?;
                let resolved_notes: Option<String> = row.get(14)?;
                let created_at: i64 = row.get(15)?;
                Ok((
                    id, project_id, feature_id, session_id, handoff_id, reflection_type_str,
                    shortcuts_taken, tests_skipped, tests_removed, known_limitations,
                    deferred_work, technical_debt, resolved, resolved_at, resolved_notes,
                    created_at,
                ))
            },
        )?;
        for row in rows {
            let (
                id, project_id, feature_id, session_id, handoff_id, reflection_type_str,
                shortcuts_taken, tests_skipped, tests_removed, known_limitations,
                deferred_work, technical_debt, resolved, resolved_at, resolved_notes,
                created_at,
            ) = row?;
            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = make_composite_id(alias, &project_id);
            let agg_feature_id =
                feature_id.as_deref().map(|fid| make_composite_id(alias, fid));
            let agg_session_id =
                session_id.as_deref().map(|sid| make_composite_id(alias, sid));
            results.push(ActivityItem::QualityReflection(AggregatedQualityReflection {
                id,
                project_id,
                feature_id,
                session_id,
                handoff_id,
                reflection_type: parse_reflection_type(&reflection_type_str),
                shortcuts_taken,
                tests_skipped,
                tests_removed,
                known_limitations,
                deferred_work,
                technical_debt,
                resolved,
                resolved_at,
                resolved_notes,
                created_at,
                meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_project_id,
                agg_feature_id,
                agg_session_id,
            }));
        }
        Ok(())
    })?;
    Ok(results)
}

/// Collect sessions (where started_at IS NOT NULL) for the activity feed.
fn collect_sessions_for_feed(
    db: &crate::connection::DbConnection,
    alias: &str,
    cursor_ts: Option<i64>,
    cursor_meta_id: Option<&str>,
    fetch_limit: i64,
    local_project_id: Option<&str>,
) -> DbResult<Vec<ActivityItem>> {
    let now = now_secs();
    let mut conditions: Vec<String> = vec!["started_at IS NOT NULL".to_string()];
    let mut params: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(pid) = local_project_id {
        conditions.push("project_id = ?".to_string());
        params.push(Box::new(pid.to_string()));
    }

    if let (Some(ts), Some(mid)) = (cursor_ts, cursor_meta_id) {
        let local_cursor_id = mid.split_once(':').map(|(_, id)| id).unwrap_or(mid);
        conditions.push(
            "(started_at < ? OR (started_at = ? AND id > ?))".to_string(),
        );
        params.push(Box::new(ts));
        params.push(Box::new(ts));
        params.push(Box::new(local_cursor_id.to_string()));
    }

    let where_clause = build_where(&conditions);
    let sql = format!(
        "SELECT id, project_id, session_number, status, is_initializer, started_at, \
         completed_at, progress_notes \
         FROM sessions{where_clause} \
         ORDER BY started_at DESC, id ASC \
         LIMIT {fetch_limit}"
    );

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            |row| {
                let id: String = row.get(0)?;
                let project_id: String = row.get(1)?;
                let session_number: i64 = row.get(2)?;
                let status_str: String = row.get(3)?;
                let is_initializer: i64 = row.get(4)?;
                let started_at: Option<i64> = row.get(5)?;
                let completed_at: Option<i64> = row.get(6)?;
                let progress_notes: Option<String> = row.get(7)?;
                Ok((
                    id, project_id, session_number, status_str, is_initializer, started_at,
                    completed_at, progress_notes,
                ))
            },
        )?;
        for row in rows {
            let (
                id, project_id, session_number, status_str, is_initializer, started_at,
                completed_at, progress_notes,
            ) = row?;
            let status = parse_session_status(&status_str);
            let session_for_status = conductor_core::Session {
                id: id.clone(),
                project_id: project_id.clone(),
                session_number,
                status: status.clone(),
                is_initializer,
                started_at,
                completed_at,
                progress_notes: progress_notes.clone(),
            };
            let effective = get_effective_session_status(&session_for_status, now);
            let display_status = if effective != status { Some(effective) } else { None };
            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = make_composite_id(alias, &project_id);
            results.push(ActivityItem::Session(AggregatedSession {
                id,
                project_id,
                session_number,
                status,
                is_initializer,
                started_at,
                completed_at,
                progress_notes,
                meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_project_id,
                display_status,
            }));
        }
        Ok(())
    })?;
    Ok(results)
}

/// Collect features (where updated_at IS NOT NULL) for the activity feed.
fn collect_features_for_feed(
    db: &crate::connection::DbConnection,
    alias: &str,
    cursor_ts: Option<i64>,
    cursor_meta_id: Option<&str>,
    fetch_limit: i64,
    local_project_id: Option<&str>,
) -> DbResult<Vec<ActivityItem>> {
    let mut conditions: Vec<String> = vec!["updated_at IS NOT NULL".to_string()];
    let mut params: Vec<Box<dyn ToSql>> = Vec::new();

    if let Some(pid) = local_project_id {
        conditions.push("project_id = ?".to_string());
        params.push(Box::new(pid.to_string()));
    }

    if let (Some(ts), Some(mid)) = (cursor_ts, cursor_meta_id) {
        let local_cursor_id = mid.split_once(':').map(|(_, id)| id).unwrap_or(mid);
        conditions.push(
            "(updated_at < ? OR (updated_at = ? AND id > ?))".to_string(),
        );
        params.push(Box::new(ts));
        params.push(Box::new(ts));
        params.push(Box::new(local_cursor_id.to_string()));
    }

    let where_clause = build_where(&conditions);

    let mut results = Vec::new();
    db.with_conn(|conn| {
        let archive_reason_expr = if table_has_column(conn, "features", "archive_reason")? {
            "archive_reason"
        } else {
            "NULL AS archive_reason"
        };
        let sql = format!(
            "SELECT id, project_id, category, phase, description, steps, depends_on, status, \
             priority, attempt_count, last_error, updated_at, session_id, commit_hash, {archive_reason_expr} \
             FROM features{where_clause} \
             ORDER BY updated_at DESC, id ASC \
             LIMIT {fetch_limit}"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())),
            |row| {
                let id: String = row.get(0)?;
                let project_id: String = row.get(1)?;
                let category: String = row.get(2)?;
                let phase: i64 = row.get(3)?;
                let description: String = row.get(4)?;
                let steps: Option<String> = row.get(5)?;
                let depends_on: Option<String> = row.get(6)?;
                let status_str: String = row.get(7)?;
                let priority: i64 = row.get(8)?;
                let attempt_count: i64 = row.get(9)?;
                let last_error: Option<String> = row.get(10)?;
                let updated_at: Option<i64> = row.get(11)?;
                let session_id: Option<String> = row.get(12)?;
                let commit_hash: Option<String> = row.get(13)?;
                let archive_reason: Option<String> = row.get(14)?;
                Ok((
                    id, project_id, category, phase, description, steps, depends_on, status_str,
                    priority, attempt_count, last_error, updated_at, session_id, commit_hash,
                    archive_reason,
                ))
            },
        )?;
        for row in rows {
            let (
                id, project_id, category, phase, description, steps, depends_on, status_str,
                priority, attempt_count, last_error, updated_at, session_id, commit_hash,
                archive_reason,
            ) = row?;
            let meta_id = make_composite_id(alias, &id);
            let agg_project_id = make_composite_id(alias, &project_id);
            results.push(ActivityItem::Feature(AggregatedFeature {
                id,
                project_id,
                category,
                phase,
                description,
                steps,
                depends_on,
                status: parse_feature_status(&status_str),
                priority,
                attempt_count,
                last_error,
                updated_at,
                session_id,
                commit_hash,
                archive_reason,
                meta_id,
                source_db: db.path.clone(),
                source_alias: alias.to_string(),
                agg_project_id,
            }));
        }
        Ok(())
    })?;
    Ok(results)
}

/// Query the activity feed across all databases, returning a paginated result.
///
/// Items are sorted by timestamp DESC, meta_id ASC as a tiebreaker.
/// Pagination uses an opaque cursor string.
pub fn query_activity_feed(
    pool: &ConnectionPool,
    filters: &ActivityFeedFilters,
) -> DbResult<ActivityFeedPage> {
    let limit = filters
        .limit
        .unwrap_or(ACTIVITY_FEED_DEFAULT_LIMIT)
        .min(ACTIVITY_FEED_MAX_LIMIT)
        .max(1);

    // fetch one extra to detect whether there are more pages
    let fetch_limit = limit + 1;

    // Parse cursor
    let (cursor_ts, cursor_meta_id): (Option<i64>, Option<String>) =
        if let Some(ref c) = filters.cursor {
            match decode_activity_cursor(c) {
                Some((ts, mid)) => (Some(ts), Some(mid)),
                None => (None, None),
            }
        } else {
            (None, None)
        };

    // Determine which entity kinds to collect
    let want_all = filters.entity_kinds.as_ref().map(|v| v.is_empty()).unwrap_or(true);
    let wants_kind = |kind: &str| -> bool {
        if want_all {
            return true;
        }
        filters
            .entity_kinds
            .as_ref()
            .map(|v| v.iter().any(|k| k == kind))
            .unwrap_or(true)
    };

    let mut all_items: Vec<ActivityItem> = Vec::new();

    for db in pool.get_active_databases() {
        let alias = &db.alias;

        if let Some(ref fa) = filters.source_alias
            && fa != alias
        {
            continue;
        }

        // Resolve project_id filter to local DB id
        let local_project_id: Option<String> = if let Some(ref pid) = filters.project_id {
            match extract_local_id(pid, alias) {
                Some(local) => Some(local.to_string()),
                None => continue, // project not in this DB
            }
        } else {
            None
        };

        let cursor_mid_ref = cursor_meta_id.as_deref();

        if wants_kind("commit") {
            let items = collect_commits_for_feed(
                &db, alias, cursor_ts, cursor_mid_ref, fetch_limit,
                local_project_id.as_deref(),
            )?;
            all_items.extend(items);
        }

        if wants_kind("handoff") {
            let items = collect_handoffs_for_feed(
                &db, alias, cursor_ts, cursor_mid_ref, fetch_limit,
                local_project_id.as_deref(),
            )?;
            all_items.extend(items);
        }

        if wants_kind("feature_error") {
            let items = collect_feature_errors_for_feed(
                &db, alias, cursor_ts, cursor_mid_ref, fetch_limit,
                local_project_id.as_deref(),
            )?;
            all_items.extend(items);
        }

        if wants_kind("quality_reflection") {
            let items = collect_quality_reflections_for_feed(
                &db, alias, cursor_ts, cursor_mid_ref, fetch_limit,
                local_project_id.as_deref(),
            )?;
            all_items.extend(items);
        }

        if wants_kind("session") {
            let items = collect_sessions_for_feed(
                &db, alias, cursor_ts, cursor_mid_ref, fetch_limit,
                local_project_id.as_deref(),
            )?;
            all_items.extend(items);
        }

        if wants_kind("feature") {
            let items = collect_features_for_feed(
                &db, alias, cursor_ts, cursor_mid_ref, fetch_limit,
                local_project_id.as_deref(),
            )?;
            all_items.extend(items);
        }
    }

    // Merge sort: timestamp DESC, meta_id ASC as tiebreaker
    all_items.sort_by(|a, b| {
        let ts_cmp = b.activity_timestamp().cmp(&a.activity_timestamp());
        if ts_cmp != std::cmp::Ordering::Equal {
            return ts_cmp;
        }
        a.activity_meta_id().cmp(b.activity_meta_id())
    });

    // Paginate: take limit items, detect has_more from the extra item
    let has_more = all_items.len() > limit as usize;
    all_items.truncate(limit as usize);

    let next_cursor = if has_more {
        all_items.last().map(|item| {
            encode_activity_cursor(item.activity_timestamp(), item.activity_meta_id())
        })
    } else {
        None
    };

    Ok(ActivityFeedPage {
        items: all_items,
        next_cursor,
        has_more,
    })
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use tempfile::NamedTempFile;

    // =========================================================
    // TEST DB INFRASTRUCTURE
    // =========================================================

    /// Create a V2 test database file with all tables
    fn create_v2_db() -> NamedTempFile {
        let f = NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                project_type TEXT NOT NULL DEFAULT 'rust',
                workspace_path TEXT,
                depends_on TEXT,
                ready_threshold INTEGER NOT NULL DEFAULT 2,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE sessions (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                session_number INTEGER NOT NULL DEFAULT 1,
                status TEXT NOT NULL DEFAULT 'pending',
                is_initializer INTEGER NOT NULL DEFAULT 0,
                started_at INTEGER,
                completed_at INTEGER,
                progress_notes TEXT
            );
            CREATE TABLE features (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'general',
                phase INTEGER NOT NULL DEFAULT 1,
                description TEXT NOT NULL DEFAULT '',
                steps TEXT,
                depends_on TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                priority INTEGER NOT NULL DEFAULT 0,
                attempt_count INTEGER NOT NULL DEFAULT 0,
                last_error TEXT,
                updated_at INTEGER,
                session_id TEXT,
                commit_hash TEXT,
                archive_reason TEXT
            );
            CREATE TABLE memories (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                name TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                tags TEXT,
                memory_type TEXT NOT NULL DEFAULT 'general',
                importance REAL NOT NULL DEFAULT 0.5,
                access_count INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL DEFAULT 0,
                last_accessed_at INTEGER
            );
            CREATE TABLE memory_associations (
                id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                relation TEXT NOT NULL DEFAULT 'related_to',
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE handoffs (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                session_id TEXT,
                current_task TEXT,
                next_steps TEXT,
                blockers TEXT,
                files_modified TEXT,
                git_commit TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE commits (
                id TEXT PRIMARY KEY,
                feature_id TEXT NOT NULL,
                session_id TEXT,
                commit_hash TEXT NOT NULL,
                message TEXT,
                files_changed TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE feature_errors (
                id TEXT PRIMARY KEY,
                feature_id TEXT NOT NULL,
                session_id TEXT,
                error TEXT NOT NULL DEFAULT '',
                error_type TEXT NOT NULL DEFAULT 'other',
                stack_trace TEXT,
                attempt_number INTEGER NOT NULL DEFAULT 1,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE quality_reflections (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                feature_id TEXT,
                session_id TEXT,
                handoff_id TEXT,
                reflection_type TEXT NOT NULL DEFAULT 'feature_complete',
                shortcuts_taken TEXT,
                tests_skipped TEXT,
                tests_removed TEXT,
                known_limitations TEXT,
                deferred_work TEXT,
                technical_debt TEXT,
                resolved INTEGER NOT NULL DEFAULT 0,
                resolved_at INTEGER,
                resolved_notes TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            ",
        )
        .unwrap();
        f
    }

    /// Create a V1 test database file (projects + memories with integer importance, no associations)
    fn create_v1_db() -> NamedTempFile {
        let f = NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                project_type TEXT NOT NULL DEFAULT 'rust',
                workspace_path TEXT,
                depends_on TEXT,
                ready_threshold INTEGER NOT NULL DEFAULT 2,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE sessions (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                session_number INTEGER NOT NULL DEFAULT 1,
                status TEXT NOT NULL DEFAULT 'pending',
                is_initializer INTEGER NOT NULL DEFAULT 0,
                started_at INTEGER,
                completed_at INTEGER,
                progress_notes TEXT
            );
            CREATE TABLE features (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'general',
                phase INTEGER NOT NULL DEFAULT 1,
                description TEXT NOT NULL DEFAULT '',
                steps TEXT,
                depends_on TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                priority INTEGER NOT NULL DEFAULT 0,
                attempt_count INTEGER NOT NULL DEFAULT 0,
                last_error TEXT,
                updated_at INTEGER,
                session_id TEXT,
                commit_hash TEXT,
                archive_reason TEXT
            );
            CREATE TABLE memories (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                name TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                importance INTEGER
            );
            CREATE TABLE handoffs (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                session_id TEXT,
                current_task TEXT,
                next_steps TEXT,
                blockers TEXT,
                files_modified TEXT,
                git_commit TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE commits (
                id TEXT PRIMARY KEY,
                feature_id TEXT NOT NULL,
                session_id TEXT,
                commit_hash TEXT NOT NULL,
                message TEXT,
                files_changed TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE feature_errors (
                id TEXT PRIMARY KEY,
                feature_id TEXT NOT NULL,
                session_id TEXT,
                error TEXT NOT NULL DEFAULT '',
                error_type TEXT NOT NULL DEFAULT 'other',
                stack_trace TEXT,
                attempt_number INTEGER NOT NULL DEFAULT 1,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE quality_reflections (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                feature_id TEXT,
                session_id TEXT,
                handoff_id TEXT,
                reflection_type TEXT NOT NULL DEFAULT 'feature_complete',
                shortcuts_taken TEXT,
                tests_skipped TEXT,
                tests_removed TEXT,
                known_limitations TEXT,
                deferred_work TEXT,
                technical_debt TEXT,
                resolved INTEGER NOT NULL DEFAULT 0,
                resolved_at INTEGER,
                resolved_notes TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            ",
        )
        .unwrap();
        f
    }

    /// Create a pre-v1 legacy DB: no features.archive_reason and no memories.importance.
    fn create_pre_v1_db() -> NamedTempFile {
        let f = NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                project_type TEXT NOT NULL DEFAULT 'rust',
                workspace_path TEXT,
                depends_on TEXT,
                ready_threshold INTEGER NOT NULL DEFAULT 2,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE sessions (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                session_number INTEGER NOT NULL DEFAULT 1,
                status TEXT NOT NULL DEFAULT 'pending',
                is_initializer INTEGER NOT NULL DEFAULT 0,
                started_at INTEGER,
                completed_at INTEGER,
                progress_notes TEXT
            );
            CREATE TABLE features (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'general',
                phase INTEGER NOT NULL DEFAULT 1,
                description TEXT NOT NULL DEFAULT '',
                steps TEXT,
                depends_on TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                priority INTEGER NOT NULL DEFAULT 0,
                attempt_count INTEGER NOT NULL DEFAULT 0,
                last_error TEXT,
                updated_at INTEGER,
                session_id TEXT,
                commit_hash TEXT
            );
            CREATE TABLE memories (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                name TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE handoffs (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                session_id TEXT,
                current_task TEXT,
                next_steps TEXT,
                blockers TEXT,
                files_modified TEXT,
                git_commit TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE commits (
                id TEXT PRIMARY KEY,
                feature_id TEXT NOT NULL,
                session_id TEXT,
                commit_hash TEXT NOT NULL,
                message TEXT,
                files_changed TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE feature_errors (
                id TEXT PRIMARY KEY,
                feature_id TEXT NOT NULL,
                session_id TEXT,
                error TEXT NOT NULL DEFAULT '',
                error_type TEXT NOT NULL DEFAULT 'other',
                stack_trace TEXT,
                attempt_number INTEGER NOT NULL DEFAULT 1,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE quality_reflections (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                feature_id TEXT,
                session_id TEXT,
                handoff_id TEXT,
                reflection_type TEXT NOT NULL DEFAULT 'feature_complete',
                shortcuts_taken TEXT,
                tests_skipped TEXT,
                tests_removed TEXT,
                known_limitations TEXT,
                deferred_work TEXT,
                technical_debt TEXT,
                resolved INTEGER NOT NULL DEFAULT 0,
                resolved_at INTEGER,
                resolved_notes TEXT,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            ",
        )
        .unwrap();
        f
    }

    /// Open a database file with a ConnectionPool
    fn open_pool(db_file: &NamedTempFile) -> ConnectionPool {
        let pool = ConnectionPool::new();
        pool.open_database(db_file.path()).unwrap();
        pool
    }

    // ---- Insert helpers ----

    fn insert_project(conn: &Connection, id: &str, name: &str, project_type: &str) {
        conn.execute(
            "INSERT INTO projects (id, name, project_type, created_at) VALUES (?1, ?2, ?3, 0)",
            rusqlite::params![id, name, project_type],
        )
        .unwrap();
    }

    fn insert_session(conn: &Connection, id: &str, project_id: &str, status: &str) {
        conn.execute(
            "INSERT INTO sessions (id, project_id, session_number, status) VALUES (?1, ?2, 1, ?3)",
            rusqlite::params![id, project_id, status],
        )
        .unwrap();
    }

    fn insert_feature(conn: &Connection, id: &str, project_id: &str, status: &str) {
        conn.execute(
            "INSERT INTO features (id, project_id, category, phase, description, status) VALUES (?1, ?2, 'general', 1, 'Test feature', ?3)",
            rusqlite::params![id, project_id, status],
        )
        .unwrap();
    }

    fn insert_memory_v2(
        conn: &Connection,
        id: &str,
        project_id: Option<&str>,
        name: &str,
        memory_type: &str,
        importance: f64,
        tags: Option<&str>,
    ) {
        conn.execute(
            "INSERT INTO memories (id, project_id, name, content, memory_type, importance, tags, created_at) VALUES (?1, ?2, ?3, 'content', ?4, ?5, ?6, 1000)",
            rusqlite::params![id, project_id, name, memory_type, importance, tags],
        )
        .unwrap();
    }

    fn insert_memory_v1(
        conn: &Connection,
        id: &str,
        project_id: Option<&str>,
        name: &str,
        importance: Option<i64>,
    ) {
        conn.execute(
            "INSERT INTO memories (id, project_id, name, content, importance) VALUES (?1, ?2, ?3, 'content', ?4)",
            rusqlite::params![id, project_id, name, importance],
        )
        .unwrap();
    }

    fn insert_memory_pre_v1(conn: &Connection, id: &str, project_id: Option<&str>, name: &str) {
        conn.execute(
            "INSERT INTO memories (id, project_id, name, content) VALUES (?1, ?2, ?3, 'content')",
            rusqlite::params![id, project_id, name],
        )
        .unwrap();
    }

    fn insert_memory_association(
        conn: &Connection,
        id: &str,
        source_id: &str,
        target_id: &str,
        relation: &str,
    ) {
        conn.execute(
            "INSERT INTO memory_associations (id, source_id, target_id, relation, created_at) VALUES (?1, ?2, ?3, ?4, 1000)",
            rusqlite::params![id, source_id, target_id, relation],
        )
        .unwrap();
    }

    fn insert_handoff(conn: &Connection, id: &str, project_id: &str, session_id: &str) {
        conn.execute(
            "INSERT INTO handoffs (id, project_id, session_id, created_at) VALUES (?1, ?2, ?3, 1000)",
            rusqlite::params![id, project_id, session_id],
        )
        .unwrap();
    }

    fn insert_commit(
        conn: &Connection,
        id: &str,
        feature_id: &str,
        session_id: &str,
        commit_hash: &str,
    ) {
        conn.execute(
            "INSERT INTO commits (id, feature_id, session_id, commit_hash, created_at) VALUES (?1, ?2, ?3, ?4, 1000)",
            rusqlite::params![id, feature_id, session_id, commit_hash],
        )
        .unwrap();
    }

    fn insert_feature_error(
        conn: &Connection,
        id: &str,
        feature_id: &str,
        session_id: &str,
        error_type: &str,
    ) {
        conn.execute(
            "INSERT INTO feature_errors (id, feature_id, session_id, error, error_type, attempt_number, created_at) VALUES (?1, ?2, ?3, 'some error', ?4, 1, 1000)",
            rusqlite::params![id, feature_id, session_id, error_type],
        )
        .unwrap();
    }

    fn insert_quality_reflection(
        conn: &Connection,
        id: &str,
        project_id: &str,
        reflection_type: &str,
        resolved: i64,
    ) {
        conn.execute(
            "INSERT INTO quality_reflections (id, project_id, reflection_type, resolved, created_at) VALUES (?1, ?2, ?3, ?4, 1000)",
            rusqlite::params![id, project_id, reflection_type, resolved],
        )
        .unwrap();
    }

    /// Write to a DB file through a write connection (pool opens read-only)
    fn with_write_conn(db_file: &NamedTempFile, f: impl FnOnce(&Connection)) {
        let conn = Connection::open(db_file.path()).unwrap();
        f(&conn);
    }

    // =========================================================
    // HELPER FUNCTION TESTS
    // =========================================================

    // --- build_where ---

    #[test]
    fn build_where_empty_conditions_returns_empty() {
        assert_eq!(build_where(&[]), "");
    }

    #[test]
    fn build_where_single_condition() {
        let conditions = vec!["status = ?".to_string()];
        assert_eq!(build_where(&conditions), " WHERE status = ?");
    }

    #[test]
    fn build_where_multiple_conditions_joined_with_and() {
        let conditions = vec![
            "status = ?".to_string(),
            "project_id = ?".to_string(),
            "phase = ?".to_string(),
        ];
        assert_eq!(
            build_where(&conditions),
            " WHERE status = ? AND project_id = ? AND phase = ?"
        );
    }

    // --- extract_local_id ---

    #[test]
    fn extract_local_id_matching_alias() {
        assert_eq!(extract_local_id("myalias:uuid-123", "myalias"), Some("uuid-123"));
    }

    #[test]
    fn extract_local_id_mismatched_alias_returns_none() {
        assert_eq!(extract_local_id("otheralias:uuid-123", "myalias"), None);
    }

    #[test]
    fn extract_local_id_no_colon_returns_none() {
        assert_eq!(extract_local_id("nocolon", "myalias"), None);
    }

    #[test]
    fn extract_local_id_preserves_colons_in_id() {
        // split_once splits on first colon only, so extra colons go into the ID
        assert_eq!(extract_local_id("alias:a:b:c", "alias"), Some("a:b:c"));
    }

    // --- parse_feature_status ---

    #[test]
    fn parse_feature_status_all_variants() {
        assert!(matches!(parse_feature_status("pending"), FeatureStatus::Pending));
        assert!(matches!(parse_feature_status("in_progress"), FeatureStatus::InProgress));
        assert!(matches!(parse_feature_status("passed"), FeatureStatus::Passed));
        assert!(matches!(parse_feature_status("failed"), FeatureStatus::Failed));
        assert!(matches!(parse_feature_status("blocked"), FeatureStatus::Blocked));
        assert!(matches!(parse_feature_status("archived"), FeatureStatus::Archived));
    }

    #[test]
    fn parse_feature_status_unknown_defaults_to_pending() {
        assert!(matches!(parse_feature_status("unknown_xyz"), FeatureStatus::Pending));
        assert!(matches!(parse_feature_status(""), FeatureStatus::Pending));
    }

    // --- parse_session_status ---

    #[test]
    fn parse_session_status_all_variants() {
        assert!(matches!(parse_session_status("active"), SessionStatus::Active));
        assert!(matches!(parse_session_status("completed"), SessionStatus::Completed));
        assert!(matches!(parse_session_status("pending"), SessionStatus::Pending));
    }

    #[test]
    fn parse_session_status_unknown_defaults_to_pending() {
        assert!(matches!(parse_session_status("bogus"), SessionStatus::Pending));
    }

    // --- parse_memory_relation ---

    #[test]
    fn parse_memory_relation_all_variants() {
        assert!(matches!(parse_memory_relation("updates"), MemoryRelation::Updates));
        assert!(matches!(parse_memory_relation("contradicts"), MemoryRelation::Contradicts));
        assert!(matches!(parse_memory_relation("related_to"), MemoryRelation::RelatedTo));
        assert!(matches!(parse_memory_relation("part_of"), MemoryRelation::PartOf));
    }

    #[test]
    fn parse_memory_relation_unknown_defaults_to_related_to() {
        assert!(matches!(parse_memory_relation("unknown"), MemoryRelation::RelatedTo));
    }

    // --- parse_error_type ---

    #[test]
    fn parse_error_type_all_variants() {
        assert!(matches!(parse_error_type("test_failure"), ErrorType::TestFailure));
        assert!(matches!(parse_error_type("build_error"), ErrorType::BuildError));
        assert!(matches!(parse_error_type("runtime_error"), ErrorType::RuntimeError));
        assert!(matches!(parse_error_type("blocked"), ErrorType::Blocked));
        assert!(matches!(parse_error_type("other"), ErrorType::Other));
    }

    #[test]
    fn parse_error_type_unknown_defaults_to_other() {
        assert!(matches!(parse_error_type("mystery"), ErrorType::Other));
    }

    // --- parse_reflection_type ---

    #[test]
    fn parse_reflection_type_all_variants() {
        assert!(matches!(
            parse_reflection_type("session_complete"),
            ReflectionType::SessionComplete
        ));
        assert!(matches!(parse_reflection_type("handoff"), ReflectionType::Handoff));
        assert!(matches!(
            parse_reflection_type("feature_complete"),
            ReflectionType::FeatureComplete
        ));
    }

    #[test]
    fn parse_reflection_type_unknown_defaults_to_feature_complete() {
        assert!(matches!(parse_reflection_type("bogus"), ReflectionType::FeatureComplete));
    }

    // =========================================================
    // QUERY_PROJECTS TESTS
    // =========================================================

    #[test]
    fn query_projects_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_projects_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Alpha", "rust");
            insert_project(conn, "p2", "Beta", "node");
        });
        let pool = open_pool(&db);
        let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_projects_meta_id_format_is_alias_colon_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-uuid-1", "MyProject", "rust");
        });
        let pool = open_pool(&db);
        let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let p = &results[0];
        // meta_id should be "alias:proj-uuid-1"
        assert!(p.meta_id.ends_with(":proj-uuid-1"), "meta_id: {}", p.meta_id);
        assert!(p.meta_id.contains(':'));
    }

    #[test]
    fn query_projects_display_name_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Conductor", "rust");
        });
        let pool = open_pool(&db);
        let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let p = &results[0];
        // display_name should be "name (alias)"
        assert!(
            p.display_name.starts_with("Conductor ("),
            "display_name: {}",
            p.display_name
        );
        assert!(p.display_name.ends_with(')'));
    }

    #[test]
    fn query_projects_filter_by_project_type() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Rust Project", "rust");
            insert_project(conn, "p2", "Node Project", "node");
        });
        let pool = open_pool(&db);
        let filters = ProjectFilters {
            project_type: Some("rust".to_string()),
            ..Default::default()
        };
        let results = query_projects(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].project_type, "rust");
    }

    #[test]
    fn query_projects_filter_by_search() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "conductor-desktop", "rust");
            insert_project(conn, "p2", "unrelated-project", "node");
        });
        let pool = open_pool(&db);
        let filters = ProjectFilters {
            search: Some("conductor".to_string()),
            ..Default::default()
        };
        let results = query_projects(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "conductor-desktop");
    }

    #[test]
    fn query_projects_source_alias_filter_skips_other_dbs() {
        // Open one DB with projects and use a non-existent alias to verify filtering
        let db1 = create_v2_db();
        with_write_conn(&db1, |conn| {
            insert_project(conn, "p1", "DB1 Project", "rust");
        });
        let pool = ConnectionPool::new();
        let db1_conn = pool.open_database(db1.path()).unwrap();
        let real_alias = db1_conn.alias.clone();

        // Filter with the actual alias — should return the project
        let filters_real = ProjectFilters {
            source_alias: Some(real_alias.clone()),
            ..Default::default()
        };
        let results_real = query_projects(&pool, &filters_real).unwrap();
        assert_eq!(results_real.len(), 1, "Expected 1 result with correct alias");
        assert_eq!(results_real[0].name, "DB1 Project");

        // Filter with a non-existent alias — should return nothing
        let filters_none = ProjectFilters {
            source_alias: Some("definitely-nonexistent-alias-xyz".to_string()),
            ..Default::default()
        };
        let results_none = query_projects(&pool, &filters_none).unwrap();
        assert!(
            results_none.is_empty(),
            "Expected 0 results with wrong alias, got: {}",
            results_none.len()
        );
    }

    // =========================================================
    // QUERY_FEATURES TESTS
    // =========================================================

    #[test]
    fn query_features_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_features(&pool, &FeatureFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_features_returns_non_archived_by_default() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_feature(conn, "f2", "p1", "archived");
        });
        let pool = open_pool(&db);
        let results = query_features(&pool, &FeatureFilters::default()).unwrap();
        // archived should be excluded by default
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "f1");
    }

    #[test]
    fn query_features_include_archived_true_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_feature(conn, "f2", "p1", "archived");
        });
        let pool = open_pool(&db);
        let filters = FeatureFilters {
            include_archived: Some(true),
            ..Default::default()
        };
        let results = query_features(&pool, &filters).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_features_status_filter() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_feature(conn, "f2", "p1", "in_progress");
            insert_feature(conn, "f3", "p1", "passed");
        });
        let pool = open_pool(&db);
        let filters = FeatureFilters {
            status: Some(FeatureStatus::InProgress),
            ..Default::default()
        };
        let results = query_features(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "f2");
    }

    #[test]
    fn query_features_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-1", "Project", "rust");
            insert_feature(conn, "feat-uuid", "proj-1", "pending");
        });
        let pool = open_pool(&db);
        let results = query_features(&pool, &FeatureFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let f = &results[0];
        assert!(f.meta_id.ends_with(":feat-uuid"), "meta_id: {}", f.meta_id);
        // agg_project_id should have the same alias prefix as meta_id
        let alias: String = f.meta_id.split(':').next().unwrap().to_string();
        assert!(f.agg_project_id.starts_with(&format!("{alias}:")));
    }

    #[test]
    fn query_features_project_id_filter_uses_local_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_feature(conn, "f1", "proj-a", "pending");
            insert_feature(conn, "f2", "proj-b", "pending");
        });
        let pool = open_pool(&db);
        let db_conn = pool.get_active_databases();
        assert_eq!(db_conn.len(), 1);
        let alias = &db_conn[0].alias;
        let composite_pid = make_composite_id(alias, "proj-a");

        let filters = FeatureFilters {
            project_id: Some(composite_pid),
            ..Default::default()
        };
        let results = query_features(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "f1");
    }

    #[test]
    fn query_features_project_id_wrong_alias_skips_db() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
        });
        let pool = open_pool(&db);
        // Use a composite id with a different alias
        let filters = FeatureFilters {
            project_id: Some("wrong-alias:p1".to_string()),
            ..Default::default()
        };
        let results = query_features(&pool, &filters).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_features_limit_applied() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            for i in 0..5 {
                insert_feature(conn, &format!("f{i}"), "p1", "pending");
            }
        });
        let pool = open_pool(&db);
        let filters = FeatureFilters {
            limit: Some(3),
            ..Default::default()
        };
        let results = query_features(&pool, &filters).unwrap();
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn query_features_pre_v1_without_archive_reason_column() {
        let db = create_pre_v1_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
        });
        let pool = open_pool(&db);
        let results = query_features(&pool, &FeatureFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "f1");
        assert!(results[0].archive_reason.is_none());
    }

    // =========================================================
    // QUERY_SESSIONS TESTS
    // =========================================================

    #[test]
    fn query_sessions_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_sessions_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "s1", "p1", "active");
            insert_session(conn, "s2", "p1", "completed");
        });
        let pool = open_pool(&db);
        let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_sessions_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "sess-uuid", "p1", "active");
        });
        let pool = open_pool(&db);
        let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let s = &results[0];
        assert!(s.meta_id.ends_with(":sess-uuid"), "meta_id: {}", s.meta_id);
    }

    #[test]
    fn query_sessions_display_status_set_for_stale_active() {
        let db = create_v2_db();
        // Insert an active session with started_at far in the past (stale)
        let stale_time: i64 = 0; // Unix epoch, definitely stale
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            conn.execute(
                "INSERT INTO sessions (id, project_id, session_number, status, is_initializer, started_at) VALUES ('s1', 'p1', 1, 'active', 0, ?1)",
                rusqlite::params![stale_time],
            ).unwrap();
        });
        let pool = open_pool(&db);
        let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let s = &results[0];
        // Stale active session should have display_status = Some(Completed)
        assert!(
            s.display_status.is_some(),
            "Expected display_status to be Some for stale active session"
        );
        assert!(matches!(s.display_status, Some(SessionStatus::Completed)));
    }

    #[test]
    fn query_sessions_display_status_none_for_fresh_active() {
        let db = create_v2_db();
        let now_secs = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            conn.execute(
                "INSERT INTO sessions (id, project_id, session_number, status, is_initializer, started_at) VALUES ('s1', 'p1', 1, 'active', 0, ?1)",
                rusqlite::params![now_secs],
            ).unwrap();
        });
        let pool = open_pool(&db);
        let results = query_sessions(&pool, &SessionFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        // Fresh active session should have no display_status override
        assert!(
            results[0].display_status.is_none(),
            "display_status should be None for fresh session"
        );
    }

    #[test]
    fn query_sessions_filter_by_project_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_session(conn, "s1", "proj-a", "active");
            insert_session(conn, "s2", "proj-b", "active");
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-a");
        let filters = SessionFilters {
            project_id: Some(composite_pid),
            ..Default::default()
        };
        let results = query_sessions(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "s1");
    }

    // =========================================================
    // QUERY_MEMORIES TESTS
    // =========================================================

    #[test]
    fn query_memories_v2_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_memories_v2_returns_all_columns() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "test-memory", "pattern", 0.8, Some("[\"rust\"]"));
        });
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let m = &results[0];
        assert_eq!(m.memory_type, "pattern");
        assert!((m.importance - 0.8).abs() < f64::EPSILON);
        assert_eq!(m.tags, Some("[\"rust\"]".to_string()));
        assert!(!m.is_legacy);
        assert_eq!(m.created_at, 1000);
    }

    #[test]
    fn query_memories_v2_parsed_tags() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem", "general", 0.5, Some("[\"a\",\"b\"]"));
        });
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert_eq!(results[0].parsed_tags, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn query_memories_v2_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "mem-uuid", None, "mem", "general", 0.5, None);
        });
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        let m = &results[0];
        assert!(m.meta_id.ends_with(":mem-uuid"), "meta_id: {}", m.meta_id);
    }

    #[test]
    fn query_memories_v2_filter_by_memory_type() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "pattern", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "decision", 0.5, None);
        });
        let pool = open_pool(&db);
        let filters = MemoryFilters {
            memory_type: Some("pattern".to_string()),
            ..Default::default()
        };
        let results = query_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "m1");
    }

    #[test]
    fn query_memories_v2_filter_by_min_importance() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "low", "general", 0.3, None);
            insert_memory_v2(conn, "m2", None, "high", "general", 0.9, None);
        });
        let pool = open_pool(&db);
        let filters = MemoryFilters {
            min_importance: Some(0.7),
            ..Default::default()
        };
        let results = query_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "m2");
    }

    #[test]
    fn query_memories_v2_filter_by_tags() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(
                conn,
                "m1",
                None,
                "rust-mem",
                "general",
                0.5,
                Some("[\"rust\",\"patterns\"]"),
            );
            insert_memory_v2(conn, "m2", None, "other-mem", "general", 0.5, Some("[\"python\"]"));
        });
        let pool = open_pool(&db);
        let filters = MemoryFilters {
            tags: Some(vec!["rust".to_string()]),
            ..Default::default()
        };
        let results = query_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "m1");
    }

    #[test]
    fn query_memories_v1_normalizes_importance() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            // V1 stores importance as integer (0-10)
            insert_memory_v1(conn, "m1", None, "mem", Some(7));
        });
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let m = &results[0];
        // 7 / 10.0 = 0.7
        assert!((m.importance - 0.7).abs() < f64::EPSILON, "importance: {}", m.importance);
        assert_eq!(m.memory_type, "general");
        assert!(!m.is_legacy); // importance is Some(7), not legacy
    }

    #[test]
    fn query_memories_v1_null_importance_is_legacy() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1(conn, "m1", None, "legacy-mem", None);
        });
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let m = &results[0];
        assert!(m.is_legacy, "Should be marked as legacy");
        // normalize_memory_importance(None) = 0.5
        assert!((m.importance - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn query_memories_v1_min_importance_filter_scales() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            // V1: importance stored as integer 0-10
            insert_memory_v1(conn, "m1", None, "low", Some(3)); // 0.3 effective
            insert_memory_v1(conn, "m2", None, "high", Some(8)); // 0.8 effective
        });
        let pool = open_pool(&db);
        // min_importance = 0.5 => filter: importance >= 5 (in integer terms)
        let filters = MemoryFilters {
            min_importance: Some(0.5),
            ..Default::default()
        };
        let results = query_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "m2");
    }

    #[test]
    fn query_memories_pre_v1_without_importance_defaults_to_legacy_half() {
        let db = create_pre_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_pre_v1(conn, "m1", None, "legacy");
        });
        let pool = open_pool(&db);
        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "m1");
        assert!(results[0].is_legacy);
        assert!((results[0].importance - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn query_memories_pre_v1_min_importance_above_half_returns_none() {
        let db = create_pre_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_pre_v1(conn, "m1", None, "legacy");
        });
        let pool = open_pool(&db);
        let filters = MemoryFilters {
            min_importance: Some(0.8),
            ..Default::default()
        };
        let results = query_memories(&pool, &filters).unwrap();
        assert!(results.is_empty());
    }

    // =========================================================
    // QUERY_MEMORY_ASSOCIATIONS TESTS
    // =========================================================

    #[test]
    fn query_memory_associations_v1_db_skipped() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1(conn, "m1", None, "mem1", Some(5));
            insert_memory_v1(conn, "m2", None, "mem2", Some(5));
        });
        let pool = open_pool(&db);
        // V1 DB has no memory_associations table — should return empty without error
        let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_memory_associations_v2_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_memory_associations_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.5, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.5, None);
            insert_memory_association(conn, "a1", "m1", "m2", "related_to");
            insert_memory_association(conn, "a2", "m2", "m3", "updates");
        });
        let pool = open_pool(&db);
        let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_memory_associations_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.5, None);
            insert_memory_association(conn, "assoc-uuid", "m1", "m2", "related_to");
        });
        let pool = open_pool(&db);
        let results = query_memory_associations(&pool, &MemoryAssociationFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let a = &results[0];
        assert!(a.meta_id.ends_with(":assoc-uuid"), "meta_id: {}", a.meta_id);
        // source_memory_id and target_memory_id should be composite
        assert!(a.source_memory_id.ends_with(":m1"), "source_memory_id: {}", a.source_memory_id);
        assert!(a.target_memory_id.ends_with(":m2"), "target_memory_id: {}", a.target_memory_id);
    }

    #[test]
    fn query_memory_associations_filter_by_memory_id_matches_source() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.5, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.5, None);
            insert_memory_association(conn, "a1", "m1", "m2", "related_to"); // m1 as source
            insert_memory_association(conn, "a2", "m2", "m3", "updates"); // m1 not involved
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_mid = make_composite_id(&alias, "m1");
        let filters = MemoryAssociationFilters {
            memory_id: Some(composite_mid),
            ..Default::default()
        };
        let results = query_memory_associations(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "a1");
    }

    #[test]
    fn query_memory_associations_filter_by_memory_id_matches_target() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.5, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.5, None);
            insert_memory_association(conn, "a1", "m1", "m2", "related_to"); // m2 as target
            insert_memory_association(conn, "a2", "m3", "m2", "updates"); // m2 as target
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        // Filter by m2 — should match both a1 (target) and a2 (target)
        let composite_mid = make_composite_id(&alias, "m2");
        let filters = MemoryAssociationFilters {
            memory_id: Some(composite_mid),
            ..Default::default()
        };
        let results = query_memory_associations(&pool, &filters).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_memory_associations_filter_by_relation() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.5, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.5, None);
            insert_memory_association(conn, "a1", "m1", "m2", "updates");
            insert_memory_association(conn, "a2", "m2", "m3", "related_to");
        });
        let pool = open_pool(&db);
        let filters = MemoryAssociationFilters {
            relation: Some(MemoryRelation::Updates),
            ..Default::default()
        };
        let results = query_memory_associations(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "a1");
    }

    // =========================================================
    // QUERY_HANDOFFS TESTS
    // =========================================================

    #[test]
    fn query_handoffs_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_handoffs(&pool, &HandoffFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_handoffs_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "s1", "p1", "completed");
            insert_handoff(conn, "h1", "p1", "s1");
            insert_handoff(conn, "h2", "p1", "s1");
        });
        let pool = open_pool(&db);
        let results = query_handoffs(&pool, &HandoffFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_handoffs_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "s1", "p1", "completed");
            insert_handoff(conn, "hoff-uuid", "p1", "s1");
        });
        let pool = open_pool(&db);
        let results = query_handoffs(&pool, &HandoffFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let h = &results[0];
        assert!(h.meta_id.ends_with(":hoff-uuid"), "meta_id: {}", h.meta_id);
        assert!(h.agg_project_id.ends_with(":p1"), "agg_project_id: {}", h.agg_project_id);
        assert!(h.agg_session_id.ends_with(":s1"), "agg_session_id: {}", h.agg_session_id);
    }

    #[test]
    fn query_handoffs_filter_by_session_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "s1", "p1", "completed");
            insert_session(conn, "s2", "p1", "completed");
            insert_handoff(conn, "h1", "p1", "s1");
            insert_handoff(conn, "h2", "p1", "s2");
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_sid = make_composite_id(&alias, "s1");
        let filters = HandoffFilters {
            session_id: Some(composite_sid),
            ..Default::default()
        };
        let results = query_handoffs(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "h1");
    }

    #[test]
    fn query_handoffs_filter_by_project_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_session(conn, "s1", "proj-a", "completed");
            insert_session(conn, "s2", "proj-b", "completed");
            insert_handoff(conn, "h1", "proj-a", "s1");
            insert_handoff(conn, "h2", "proj-b", "s2");
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-a");
        let filters = HandoffFilters {
            project_id: Some(composite_pid),
            ..Default::default()
        };
        let results = query_handoffs(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "h1");
    }

    // =========================================================
    // QUERY_COMMITS TESTS
    // =========================================================

    #[test]
    fn query_commits_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_commits(&pool, &CommitFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_commits_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit(conn, "c1", "f1", "s1", "abc123");
            insert_commit(conn, "c2", "f1", "s1", "def456");
        });
        let pool = open_pool(&db);
        let results = query_commits(&pool, &CommitFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_commits_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit(conn, "commit-uuid", "f1", "s1", "abc123");
        });
        let pool = open_pool(&db);
        let results = query_commits(&pool, &CommitFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let c = &results[0];
        assert!(c.meta_id.ends_with(":commit-uuid"), "meta_id: {}", c.meta_id);
        assert!(c.agg_feature_id.ends_with(":f1"), "agg_feature_id: {}", c.agg_feature_id);
        assert!(c.agg_session_id.ends_with(":s1"), "agg_session_id: {}", c.agg_session_id);
    }

    #[test]
    fn query_commits_filter_by_project_id_uses_subquery() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_feature(conn, "f1", "proj-a", "pending");
            insert_feature(conn, "f2", "proj-b", "pending");
            insert_session(conn, "s1", "proj-a", "active");
            insert_session(conn, "s2", "proj-b", "active");
            insert_commit(conn, "c1", "f1", "s1", "aaa");
            insert_commit(conn, "c2", "f2", "s2", "bbb");
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-a");
        let filters = CommitFilters {
            project_id: Some(composite_pid),
            ..Default::default()
        };
        let results = query_commits(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "c1");
    }

    #[test]
    fn query_commits_filter_by_feature_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_feature(conn, "f2", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit(conn, "c1", "f1", "s1", "aaa");
            insert_commit(conn, "c2", "f2", "s1", "bbb");
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_fid = make_composite_id(&alias, "f1");
        let filters = CommitFilters {
            feature_id: Some(composite_fid),
            ..Default::default()
        };
        let results = query_commits(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "c1");
    }

    // =========================================================
    // QUERY_FEATURE_ERRORS TESTS
    // =========================================================

    #[test]
    fn query_feature_errors_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_feature_errors(&pool, &FeatureErrorFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_feature_errors_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "failed");
            insert_session(conn, "s1", "p1", "active");
            insert_feature_error(conn, "e1", "f1", "s1", "build_error");
            insert_feature_error(conn, "e2", "f1", "s1", "test_failure");
        });
        let pool = open_pool(&db);
        let results = query_feature_errors(&pool, &FeatureErrorFilters::default()).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_feature_errors_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "failed");
            insert_session(conn, "s1", "p1", "active");
            insert_feature_error(conn, "err-uuid", "f1", "s1", "other");
        });
        let pool = open_pool(&db);
        let results = query_feature_errors(&pool, &FeatureErrorFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let e = &results[0];
        assert!(e.meta_id.ends_with(":err-uuid"), "meta_id: {}", e.meta_id);
        assert!(e.agg_feature_id.ends_with(":f1"), "agg_feature_id: {}", e.agg_feature_id);
        assert!(e.agg_session_id.ends_with(":s1"), "agg_session_id: {}", e.agg_session_id);
    }

    #[test]
    fn query_feature_errors_filter_by_error_type() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "failed");
            insert_session(conn, "s1", "p1", "active");
            insert_feature_error(conn, "e1", "f1", "s1", "build_error");
            insert_feature_error(conn, "e2", "f1", "s1", "test_failure");
        });
        let pool = open_pool(&db);
        let filters = FeatureErrorFilters {
            error_type: Some(ErrorType::BuildError),
            ..Default::default()
        };
        let results = query_feature_errors(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "e1");
        assert!(matches!(results[0].error_type, ErrorType::BuildError));
    }

    #[test]
    fn query_feature_errors_filter_by_project_id_uses_subquery() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_feature(conn, "f1", "proj-a", "failed");
            insert_feature(conn, "f2", "proj-b", "failed");
            insert_session(conn, "s1", "proj-a", "active");
            insert_session(conn, "s2", "proj-b", "active");
            insert_feature_error(conn, "e1", "f1", "s1", "other");
            insert_feature_error(conn, "e2", "f2", "s2", "other");
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-a");
        let filters = FeatureErrorFilters {
            project_id: Some(composite_pid),
            ..Default::default()
        };
        let results = query_feature_errors(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "e1");
    }

    // =========================================================
    // QUERY_QUALITY_REFLECTIONS TESTS
    // =========================================================

    #[test]
    fn query_quality_reflections_empty_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let results = query_quality_reflections(&pool, &QualityFilters::default()).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_quality_reflections_excludes_resolved_by_default() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_quality_reflection(conn, "qr1", "p1", "feature_complete", 0); // unresolved
            insert_quality_reflection(conn, "qr2", "p1", "session_complete", 1); // resolved
        });
        let pool = open_pool(&db);
        let results = query_quality_reflections(&pool, &QualityFilters::default()).unwrap();
        // By default, resolved ones are excluded
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "qr1");
        assert_eq!(results[0].resolved, 0);
    }

    #[test]
    fn query_quality_reflections_include_resolved_returns_all() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_quality_reflection(conn, "qr1", "p1", "feature_complete", 0);
            insert_quality_reflection(conn, "qr2", "p1", "session_complete", 1);
        });
        let pool = open_pool(&db);
        let filters = QualityFilters {
            include_resolved: Some(true),
            ..Default::default()
        };
        let results = query_quality_reflections(&pool, &filters).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn query_quality_reflections_meta_id_format() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-1", "Project", "rust");
            insert_quality_reflection(conn, "qr-uuid", "proj-1", "feature_complete", 0);
        });
        let pool = open_pool(&db);
        let results = query_quality_reflections(&pool, &QualityFilters::default()).unwrap();
        assert_eq!(results.len(), 1);
        let qr = &results[0];
        assert!(qr.meta_id.ends_with(":qr-uuid"), "meta_id: {}", qr.meta_id);
        assert!(qr.agg_project_id.ends_with(":proj-1"), "agg_project_id: {}", qr.agg_project_id);
    }

    #[test]
    fn query_quality_reflections_filter_by_reflection_type() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_quality_reflection(conn, "qr1", "p1", "feature_complete", 0);
            insert_quality_reflection(conn, "qr2", "p1", "handoff", 0);
        });
        let pool = open_pool(&db);
        let filters = QualityFilters {
            reflection_type: Some(ReflectionType::Handoff),
            ..Default::default()
        };
        let results = query_quality_reflections(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "qr2");
        assert!(matches!(results[0].reflection_type, ReflectionType::Handoff));
    }

    #[test]
    fn query_quality_reflections_filter_by_project_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_quality_reflection(conn, "qr1", "proj-a", "feature_complete", 0);
            insert_quality_reflection(conn, "qr2", "proj-b", "feature_complete", 0);
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-a");
        let filters = QualityFilters {
            project_id: Some(composite_pid),
            ..Default::default()
        };
        let results = query_quality_reflections(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "qr1");
    }

    // =========================================================
    // MULTI-DATABASE TESTS
    // =========================================================

    #[test]
    fn query_projects_across_multiple_dbs() {
        let db1 = create_v2_db();
        let db2 = create_v2_db();
        with_write_conn(&db1, |conn| {
            insert_project(conn, "p1", "DB1 Project", "rust");
        });
        with_write_conn(&db2, |conn| {
            // Use a different project ID to distinguish the two DBs
            insert_project(conn, "p2", "DB2 Project", "node");
        });
        let pool = ConnectionPool::new();
        pool.open_database(db1.path()).unwrap();
        pool.open_database(db2.path()).unwrap();

        let results = query_projects(&pool, &ProjectFilters::default()).unwrap();
        // Both DBs should be queried and return their respective projects
        assert_eq!(results.len(), 2);
        // Verify both projects are present (find by id, order-independent)
        let ids: Vec<&str> = results.iter().map(|p| p.id.as_str()).collect();
        assert!(ids.contains(&"p1"), "Expected p1 in results: {:?}", ids);
        assert!(ids.contains(&"p2"), "Expected p2 in results: {:?}", ids);
    }

    #[test]
    fn query_memories_v1_and_v2_mixed_pool() {
        let v1_db = create_v1_db();
        let v2_db = create_v2_db();
        with_write_conn(&v1_db, |conn| {
            insert_memory_v1(conn, "m1", None, "v1-mem", Some(5));
        });
        with_write_conn(&v2_db, |conn| {
            insert_memory_v2(conn, "m2", None, "v2-mem", "pattern", 0.8, None);
        });
        let pool = ConnectionPool::new();
        pool.open_database(v1_db.path()).unwrap();
        pool.open_database(v2_db.path()).unwrap();

        let results = query_memories(&pool, &MemoryFilters::default()).unwrap();
        assert_eq!(results.len(), 2);

        // Find the v2 memory and check is_legacy=false
        let v2_mem = results.iter().find(|m| m.id == "m2").expect("v2 memory not found");
        assert!(!v2_mem.is_legacy);
        assert_eq!(v2_mem.memory_type, "pattern");

        // Find the v1 memory and verify normalized importance
        let v1_mem = results.iter().find(|m| m.id == "m1").expect("v1 memory not found");
        assert!((v1_mem.importance - 0.5).abs() < f64::EPSILON); // 5/10 = 0.5
    }

    // =========================================================
    // QUERY_STATS TESTS
    // =========================================================

    // --- Basic tests ---

    #[test]
    fn query_stats_empty_pool_returns_zero_stats() {
        let pool = ConnectionPool::new();
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_projects, 0);
        assert_eq!(stats.total_features, 0);
        assert!(stats.features_by_status.is_empty());
        assert_eq!(stats.total_sessions, 0);
        assert_eq!(stats.active_sessions, 0);
        assert_eq!(stats.total_memories, 0);
        assert!(stats.memories_by_type.is_empty());
        assert_eq!(stats.total_associations, 0);
        assert_eq!(stats.avg_importance, 0.0);
        assert_eq!(stats.unresolved_issues, 0);
        assert_eq!(stats.database_count, 0);
    }

    #[test]
    fn query_stats_empty_v2_db_returns_zero_stats() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        // A DB with no rows should have database_count=1 but all counts zero
        assert_eq!(stats.database_count, 1);
        assert_eq!(stats.total_projects, 0);
        assert_eq!(stats.total_features, 0);
        assert!(stats.features_by_status.is_empty());
        assert_eq!(stats.total_sessions, 0);
        assert_eq!(stats.active_sessions, 0);
        assert_eq!(stats.total_memories, 0);
        assert!(stats.memories_by_type.is_empty());
        assert_eq!(stats.total_associations, 0);
        assert_eq!(stats.avg_importance, 0.0);
        assert_eq!(stats.unresolved_issues, 0);
    }

    #[test]
    fn query_stats_total_projects_counted() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Alpha", "rust");
            insert_project(conn, "p2", "Beta", "node");
            insert_project(conn, "p3", "Gamma", "python");
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_projects, 3);
    }

    #[test]
    fn query_stats_features_by_status() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_feature(conn, "f2", "p1", "pending");
            insert_feature(conn, "f3", "p1", "in_progress");
            insert_feature(conn, "f4", "p1", "passed");
            insert_feature(conn, "f5", "p1", "failed");
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_features, 5);
        assert_eq!(*stats.features_by_status.get("pending").unwrap(), 2);
        assert_eq!(*stats.features_by_status.get("in_progress").unwrap(), 1);
        assert_eq!(*stats.features_by_status.get("passed").unwrap(), 1);
        assert_eq!(*stats.features_by_status.get("failed").unwrap(), 1);
        // blocked and archived are not present
        assert!(!stats.features_by_status.contains_key("blocked"));
        assert!(!stats.features_by_status.contains_key("archived"));
    }

    #[test]
    fn query_stats_sessions_and_active() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "s1", "p1", "active");
            insert_session(conn, "s2", "p1", "active");
            insert_session(conn, "s3", "p1", "completed");
            insert_session(conn, "s4", "p1", "pending");
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_sessions, 4);
        assert_eq!(stats.active_sessions, 2);
    }

    #[test]
    fn query_stats_memories_and_by_type_v2() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "pattern", 0.8, None);
            insert_memory_v2(conn, "m3", None, "mem3", "pattern", 0.6, None);
            insert_memory_v2(conn, "m4", None, "mem4", "decision", 0.9, None);
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 4);
        assert_eq!(*stats.memories_by_type.get("general").unwrap(), 1);
        assert_eq!(*stats.memories_by_type.get("pattern").unwrap(), 2);
        assert_eq!(*stats.memories_by_type.get("decision").unwrap(), 1);
    }

    #[test]
    fn query_stats_associations_v2() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.5, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.5, None);
            insert_memory_association(conn, "a1", "m1", "m2", "related_to");
            insert_memory_association(conn, "a2", "m2", "m3", "updates");
            insert_memory_association(conn, "a3", "m1", "m3", "contradicts");
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_associations, 3);
    }

    #[test]
    fn query_stats_avg_importance_v2() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            // importances: 0.4, 0.6, 0.8 → average = 0.6
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.4, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.6, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.8, None);
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 3);
        assert!((stats.avg_importance - 0.6).abs() < 1e-9, "avg_importance: {}", stats.avg_importance);
    }

    #[test]
    fn query_stats_unresolved_issues() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_quality_reflection(conn, "qr1", "p1", "feature_complete", 0); // unresolved
            insert_quality_reflection(conn, "qr2", "p1", "session_complete", 0); // unresolved
            insert_quality_reflection(conn, "qr3", "p1", "handoff", 1);         // resolved
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.unresolved_issues, 2);
    }

    #[test]
    fn query_stats_database_count() {
        let db1 = create_v2_db();
        let db2 = create_v2_db();
        let pool = ConnectionPool::new();
        pool.open_database(db1.path()).unwrap();
        pool.open_database(db2.path()).unwrap();
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.database_count, 2);
    }

    // --- V1 tests ---

    #[test]
    fn query_stats_v1_associations_zero() {
        // V1 has no memory_associations table, so total_associations must remain 0
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1(conn, "m1", None, "mem1", Some(5));
            insert_memory_v1(conn, "m2", None, "mem2", Some(7));
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_associations, 0);
    }

    #[test]
    fn query_stats_v1_memories_all_general() {
        // V1 memories have no memory_type column, so they are all counted as "general"
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1(conn, "m1", None, "mem1", Some(5));
            insert_memory_v1(conn, "m2", None, "mem2", Some(3));
            insert_memory_v1(conn, "m3", None, "mem3", Some(8));
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 3);
        assert_eq!(*stats.memories_by_type.get("general").unwrap(), 3,
            "All V1 memories should be classified as 'general'");
        // No other types should be present
        assert_eq!(stats.memories_by_type.len(), 1);
    }

    #[test]
    fn query_stats_v1_importance_normalized() {
        // V1 importance is stored as integer (0-10); query_stats normalizes by /10.0
        // importance values: 4 and 6 → normalized: 0.4 and 0.6 → avg = 0.5
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1(conn, "m1", None, "mem1", Some(4));
            insert_memory_v1(conn, "m2", None, "mem2", Some(6));
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 2);
        // avg = (0.4 + 0.6) / 2 = 0.5
        assert!((stats.avg_importance - 0.5).abs() < 1e-9,
            "avg_importance: {}", stats.avg_importance);
    }

    #[test]
    fn query_stats_pre_v1_without_importance_uses_default_half() {
        let db = create_pre_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_pre_v1(conn, "m1", None, "legacy-1");
            insert_memory_pre_v1(conn, "m2", None, "legacy-2");
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 2);
        assert!((stats.avg_importance - 0.5).abs() < 1e-9);
    }

    // --- Multi-DB tests ---

    #[test]
    fn query_stats_accumulates_across_dbs() {
        let db1 = create_v2_db();
        let db2 = create_v2_db();

        with_write_conn(&db1, |conn| {
            insert_project(conn, "p1", "Project1", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_feature(conn, "f2", "p1", "passed");
            insert_session(conn, "s1", "p1", "active");
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.5, None);
        });

        with_write_conn(&db2, |conn| {
            insert_project(conn, "p2", "Project2", "node");
            insert_feature(conn, "f3", "p2", "pending");
            insert_session(conn, "s2", "p2", "completed");
            insert_session(conn, "s3", "p2", "active");
            insert_memory_v2(conn, "m2", None, "mem2", "pattern", 0.7, None);
        });

        let pool = ConnectionPool::new();
        pool.open_database(db1.path()).unwrap();
        pool.open_database(db2.path()).unwrap();
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.database_count, 2);
        assert_eq!(stats.total_projects, 2);
        assert_eq!(stats.total_features, 3);
        assert_eq!(stats.total_sessions, 3);
        assert_eq!(stats.active_sessions, 2);
        assert_eq!(stats.total_memories, 2);

        // features_by_status accumulated: pending=2 (f1+f3), passed=1 (f2)
        assert_eq!(*stats.features_by_status.get("pending").unwrap(), 2);
        assert_eq!(*stats.features_by_status.get("passed").unwrap(), 1);

        // memories_by_type accumulated: general=1, pattern=1
        assert_eq!(*stats.memories_by_type.get("general").unwrap(), 1);
        assert_eq!(*stats.memories_by_type.get("pattern").unwrap(), 1);
    }

    #[test]
    fn query_stats_weighted_avg_importance() {
        // DB1: 3 memories with importance 0.2, 0.4, 0.6 → sum=1.2
        // DB2: 1 memory with importance 1.0 → sum=1.0
        // Total: count=4, sum=2.2, avg=0.55
        let db1 = create_v2_db();
        let db2 = create_v2_db();

        with_write_conn(&db1, |conn| {
            insert_memory_v2(conn, "m1", None, "mem1", "general", 0.2, None);
            insert_memory_v2(conn, "m2", None, "mem2", "general", 0.4, None);
            insert_memory_v2(conn, "m3", None, "mem3", "general", 0.6, None);
        });

        with_write_conn(&db2, |conn| {
            insert_memory_v2(conn, "m4", None, "mem4", "general", 1.0, None);
        });

        let pool = ConnectionPool::new();
        pool.open_database(db1.path()).unwrap();
        pool.open_database(db2.path()).unwrap();
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 4);
        let expected_avg = (0.2 + 0.4 + 0.6 + 1.0) / 4.0; // 0.55
        assert!((stats.avg_importance - expected_avg).abs() < 1e-9,
            "avg_importance: {} (expected {})", stats.avg_importance, expected_avg);
    }

    // --- Edge cases ---

    #[test]
    fn query_stats_no_memories_avg_zero() {
        // With no memories at all, avg_importance must be 0.0 (not NaN/Inf)
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
        });
        let pool = open_pool(&db);
        let stats = query_stats(&pool).unwrap();

        assert_eq!(stats.total_memories, 0);
        assert_eq!(stats.avg_importance, 0.0,
            "avg_importance should be 0.0 when there are no memories");
        // Verify it's not NaN or infinite
        assert!(stats.avg_importance.is_finite());
    }

    // =========================================================
    // SEARCH_MEMORIES TESTS
    // =========================================================

    fn insert_memory_v2_with_content(
        conn: &Connection,
        id: &str,
        project_id: Option<&str>,
        name: &str,
        content: &str,
        memory_type: &str,
        importance: f64,
    ) {
        conn.execute(
            "INSERT INTO memories (id, project_id, name, content, memory_type, importance, tags, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, 1000)",
            rusqlite::params![id, project_id, name, content, memory_type, importance],
        )
        .unwrap();
    }

    fn insert_memory_v1_with_content(
        conn: &Connection,
        id: &str,
        project_id: Option<&str>,
        name: &str,
        content: &str,
        importance: Option<i64>,
    ) {
        conn.execute(
            "INSERT INTO memories (id, project_id, name, content, importance) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![id, project_id, name, content, importance],
        )
        .unwrap();
    }

    #[test]
    fn search_memories_empty_query_returns_empty() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "nonexistent_xyz_abc".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn search_memories_like_matches_name() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust-patterns", "some content", "pattern", 0.8);
            insert_memory_v2_with_content(conn, "m2", None, "python-tips", "other content", "general", 0.5);
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        // LIKE fallback (no FTS5 table)
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].memory.id, "m1");
        assert_eq!(results[0].search_method, "like");
    }

    #[test]
    fn search_memories_like_matches_content() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "mem1", "contains the word architecture", "general", 0.7);
            insert_memory_v2_with_content(conn, "m2", None, "mem2", "unrelated stuff here", "general", 0.5);
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "architecture".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].memory.id, "m1");
        assert_eq!(results[0].search_method, "like");
    }

    #[test]
    fn search_memories_v1_like_matches() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1_with_content(conn, "m1", None, "patterns", "rust design patterns", Some(7));
            insert_memory_v1_with_content(conn, "m2", None, "other", "unrelated content", Some(5));
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].memory.id, "m1");
        assert_eq!(results[0].search_method, "like");
        assert_eq!(results[0].rank, 0.0);
    }

    #[test]
    fn search_memories_v1_normalizes_importance() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_memory_v1_with_content(conn, "m1", None, "rust-memory", "rust content", Some(8));
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        // 8 / 10.0 = 0.8
        assert!((results[0].memory.importance - 0.8).abs() < f64::EPSILON);
        assert!(!results[0].memory.is_legacy);
    }

    #[test]
    fn search_memories_filter_by_project_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", Some("proj-1"), "rust stuff", "rust content here", "pattern", 0.8);
            insert_memory_v2_with_content(conn, "m2", Some("proj-2"), "rust stuff too", "more rust content", "pattern", 0.6);
        });
        let pool = open_pool(&db);
        // Get the alias from pool to form composite id
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-1");
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: Some(composite_pid),
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].memory.id, "m1");
    }

    #[test]
    fn search_memories_limit_applied() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust one", "rust content 1", "general", 0.9);
            insert_memory_v2_with_content(conn, "m2", None, "rust two", "rust content 2", "general", 0.8);
            insert_memory_v2_with_content(conn, "m3", None, "rust three", "rust content 3", "general", 0.7);
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: Some(2),
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn search_memories_filter_by_source_alias() {
        let db1 = create_v2_db();
        with_write_conn(&db1, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust patterns", "rust content", "pattern", 0.8);
        });
        let pool = ConnectionPool::new();
        let db1_conn = pool.open_database(db1.path()).unwrap();
        let real_alias = db1_conn.alias.clone();

        // Filter with the real alias — should return m1
        let filters_real = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: Some(real_alias.clone()),
            project_id: None,
            limit: None,
        };
        let results_real = search_memories(&pool, &filters_real).unwrap();
        assert_eq!(results_real.len(), 1, "Expected 1 result with correct alias");
        assert_eq!(results_real[0].memory.id, "m1");

        // Filter with a non-existent alias — should return nothing
        let filters_none = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: Some("definitely-nonexistent-alias-xyz".to_string()),
            project_id: None,
            limit: None,
        };
        let results_none = search_memories(&pool, &filters_none).unwrap();
        assert!(results_none.is_empty(), "Expected no results with non-existent alias");
    }

    #[test]
    fn search_memories_like_rank_is_zero() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust memory", "rust content", "general", 0.5);
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].rank, 0.0);
    }

    #[test]
    fn search_memories_mixed_v1_v2_pool() {
        let v1_db = create_v1_db();
        let v2_db = create_v2_db();
        with_write_conn(&v1_db, |conn| {
            insert_memory_v1_with_content(conn, "m1", None, "v1 rust memory", "v1 rust content", Some(5));
        });
        with_write_conn(&v2_db, |conn| {
            insert_memory_v2_with_content(conn, "m2", None, "v2 rust memory", "v2 rust content", "pattern", 0.8);
        });
        let pool = ConnectionPool::new();
        pool.open_database(v1_db.path()).unwrap();
        pool.open_database(v2_db.path()).unwrap();

        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 2);

        let ids: Vec<&str> = results.iter().map(|r| r.memory.id.as_str()).collect();
        assert!(ids.contains(&"m1"), "m1 not found in results");
        assert!(ids.contains(&"m2"), "m2 not found in results");
    }

    #[test]
    fn search_memories_fts5_path() {
        // Create a V2 DB with an FTS5 virtual table
        // Must include projects + memory_associations for V2 schema detection
        let f = tempfile::NamedTempFile::new().unwrap();
        let conn = Connection::open(f.path()).unwrap();
        conn.execute_batch(
            "
            CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                project_type TEXT NOT NULL DEFAULT 'rust',
                workspace_path TEXT,
                depends_on TEXT,
                ready_threshold INTEGER NOT NULL DEFAULT 2,
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE memory_associations (
                id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                relation TEXT NOT NULL DEFAULT 'related_to',
                created_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE memories (
                id TEXT PRIMARY KEY,
                project_id TEXT,
                name TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                tags TEXT,
                memory_type TEXT NOT NULL DEFAULT 'general',
                importance REAL NOT NULL DEFAULT 0.5,
                access_count INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL DEFAULT 0,
                last_accessed_at INTEGER
            );
            CREATE VIRTUAL TABLE memory_fts USING fts5(name, content, content=memories, content_rowid=rowid);
            ",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO memories (id, project_id, name, content, memory_type, importance, created_at) VALUES ('m1', NULL, 'rust patterns', 'architectural decisions for rust', 'pattern', 0.9, 1000)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO memory_fts(rowid, name, content) SELECT rowid, name, content FROM memories",
            [],
        )
        .unwrap();
        drop(conn);

        let pool = ConnectionPool::new();
        pool.open_database(f.path()).unwrap();

        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].memory.id, "m1");
        assert_eq!(results[0].search_method, "fts5");
        assert!(results[0].rank > 0.0, "FTS5 rank should be > 0, got {}", results[0].rank);
    }

    #[test]
    fn search_memories_fts5_fallback_on_error() {
        // V2 DB without FTS5 table — should fall back to LIKE
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust stuff", "rust content here", "general", 0.7);
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        // Should still find results via LIKE fallback
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].search_method, "like");
    }

    #[test]
    fn search_memories_result_serialization_flatten() {
        // Verify serde flatten works: _rank and _searchMethod appear at top level
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust memory", "rust content", "general", 0.5);
        });
        let pool = open_pool(&db);
        let filters = MemorySearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            project_id: None,
            limit: None,
        };
        let results = search_memories(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);

        let json = serde_json::to_string(&results[0]).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        // _rank and _searchMethod should be at the top level (flattened)
        assert!(v.get("_rank").is_some(), "_rank key missing from serialized output");
        assert!(v.get("_searchMethod").is_some(), "_searchMethod key missing");
        // Memory fields should also be at top level due to flatten
        assert!(v.get("id").is_some(), "id key missing from flattened output");
        assert!(v.get("name").is_some(), "name key missing from flattened output");
    }

    // =========================================================
    // SEARCH_GLOBAL TESTS
    // =========================================================

    // --- Helper ---

    fn insert_feature_with_desc(
        conn: &Connection,
        id: &str,
        project_id: &str,
        description: &str,
        category: &str,
    ) {
        conn.execute(
            "INSERT INTO features (id, project_id, category, phase, description, status) VALUES (?1, ?2, ?3, 1, ?4, 'pending')",
            rusqlite::params![id, project_id, category, description],
        )
        .unwrap();
    }

    fn insert_session_with_notes(
        conn: &Connection,
        id: &str,
        project_id: &str,
        notes: &str,
    ) {
        conn.execute(
            "INSERT INTO sessions (id, project_id, session_number, status, progress_notes) VALUES (?1, ?2, 1, 'active', ?3)",
            rusqlite::params![id, project_id, notes],
        )
        .unwrap();
    }

    fn insert_feature_error_with_msg(
        conn: &Connection,
        id: &str,
        feature_id: &str,
        session_id: &str,
        error_msg: &str,
    ) {
        conn.execute(
            "INSERT INTO feature_errors (id, feature_id, session_id, error, error_type, attempt_number, created_at) VALUES (?1, ?2, ?3, ?4, 'other', 1, 1000)",
            rusqlite::params![id, feature_id, session_id, error_msg],
        )
        .unwrap();
    }

    // --- Empty query always returns empty ---

    #[test]
    fn search_global_empty_query_returns_empty() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Conductor", "rust");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert!(results.is_empty(), "Empty query should return no results");
    }

    #[test]
    fn search_global_whitespace_only_query_returns_empty() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Conductor", "rust");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "   ".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert!(results.is_empty(), "Whitespace-only query should return no results");
    }

    // --- Empty pool returns empty ---

    #[test]
    fn search_global_empty_pool_returns_empty() {
        let pool = ConnectionPool::new();
        let filters = GlobalSearchFilters {
            query: "conductor".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert!(results.is_empty(), "Empty pool should return no results");
    }

    // --- No matches returns empty ---

    #[test]
    fn search_global_no_matches_returns_empty() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Alpha", "rust");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "zzz_nonexistent_xyz".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert!(results.is_empty(), "Query matching nothing should return empty");
    }

    // --- Project matching ---

    #[test]
    fn search_global_finds_matching_project() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "conductor-desktop", "rust");
            insert_project(conn, "p2", "unrelated-project", "node");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "conductor".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let project_results: Vec<_> = results
            .iter()
            .filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT)
            .collect();

        assert_eq!(project_results.len(), 1, "Expected exactly 1 project match");
        assert_eq!(project_results[0].entity_kind, conductor_core::ENTITY_KIND_PROJECT);
        assert_eq!(project_results[0].search_method, "like");
    }

    // --- Feature matching ---

    #[test]
    fn search_global_finds_matching_feature() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "implement global search functionality", "backend");
            insert_feature_with_desc(conn, "f2", "p1", "add unit tests", "testing");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "global search".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let feature_results: Vec<_> = results
            .iter()
            .filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_FEATURE)
            .collect();

        assert_eq!(feature_results.len(), 1, "Expected exactly 1 feature match");
        assert_eq!(feature_results[0].entity_kind, conductor_core::ENTITY_KIND_FEATURE);
        assert_eq!(feature_results[0].search_method, "like");
    }

    // --- Session matching ---

    #[test]
    fn search_global_finds_matching_session() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_session_with_notes(conn, "s1", "p1", "working on authentication module");
            insert_session_with_notes(conn, "s2", "p1", "unrelated notes");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "authentication".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let session_results: Vec<_> = results
            .iter()
            .filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_SESSION)
            .collect();

        assert_eq!(session_results.len(), 1, "Expected exactly 1 session match");
        assert_eq!(session_results[0].entity_kind, conductor_core::ENTITY_KIND_SESSION);
        assert_eq!(session_results[0].search_method, "like");
    }

    // --- Error matching ---

    #[test]
    fn search_global_finds_matching_error() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "some feature", "backend");
            insert_session(conn, "s1", "p1", "active");
            insert_feature_error_with_msg(conn, "e1", "f1", "s1", "compilation failed: undefined symbol");
            insert_feature_error_with_msg(conn, "e2", "f1", "s1", "test passed successfully");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "compilation failed".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let error_results: Vec<_> = results
            .iter()
            .filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_ERROR)
            .collect();

        assert_eq!(error_results.len(), 1, "Expected exactly 1 error match");
        assert_eq!(error_results[0].entity_kind, conductor_core::ENTITY_KIND_ERROR);
        assert_eq!(error_results[0].search_method, "like");
    }

    // --- Memory matching (LIKE path on V2 without FTS5) ---

    #[test]
    fn search_global_finds_matching_memory() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_memory_v2_with_content(conn, "m1", None, "rust borrow checker", "memory about rust", "pattern", 0.9);
            insert_memory_v2_with_content(conn, "m2", None, "python decorators", "python stuff", "general", 0.5);
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "borrow checker".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let memory_results: Vec<_> = results
            .iter()
            .filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_MEMORY)
            .collect();

        assert_eq!(memory_results.len(), 1, "Expected exactly 1 memory match");
        assert_eq!(memory_results[0].entity_kind, conductor_core::ENTITY_KIND_MEMORY);
    }

    // --- Multi-entity results ---

    #[test]
    fn search_global_finds_results_across_multiple_entity_kinds() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust-analyzer project", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "rust type inference feature", "backend");
            insert_session_with_notes(conn, "s1", "p1", "rust borrow checker work");
            insert_feature_error_with_msg(conn, "e1", "f1", "s1", "rust compilation error");
            insert_memory_v2_with_content(conn, "m1", None, "rust patterns", "rust memory", "general", 0.7);
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let project_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT).count();
        let feature_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_FEATURE).count();
        let session_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_SESSION).count();
        let error_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_ERROR).count();
        let memory_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_MEMORY).count();

        assert_eq!(project_count, 1, "Expected 1 project result");
        assert_eq!(feature_count, 1, "Expected 1 feature result");
        assert_eq!(session_count, 1, "Expected 1 session result");
        assert_eq!(error_count, 1, "Expected 1 error result");
        assert_eq!(memory_count, 1, "Expected 1 memory result");
    }

    // --- entity_kinds filter (allowlist) ---

    #[test]
    fn search_global_entity_kinds_filter_only_projects() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust project", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "rust feature description", "backend");
            insert_session_with_notes(conn, "s1", "p1", "rust session notes");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_PROJECT.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        assert!(
            results.iter().all(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT),
            "All results should be projects when entity_kinds=[project]"
        );
        assert!(!results.is_empty(), "Should have at least one project result");
    }

    #[test]
    fn search_global_entity_kinds_filter_only_features() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust project", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "rust feature description", "backend");
            insert_session_with_notes(conn, "s1", "p1", "rust notes");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_FEATURE.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        assert!(
            results.iter().all(|r| r.entity_kind == conductor_core::ENTITY_KIND_FEATURE),
            "All results should be features when entity_kinds=[feature]"
        );
    }

    #[test]
    fn search_global_entity_kinds_filter_only_memories() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust project", "rust");
            insert_memory_v2_with_content(conn, "m1", None, "rust patterns", "rust memory", "general", 0.7);
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_MEMORY.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        assert!(
            results.iter().all(|r| r.entity_kind == conductor_core::ENTITY_KIND_MEMORY),
            "All results should be memories when entity_kinds=[memory]"
        );
    }

    #[test]
    fn search_global_entity_kinds_multiple_kinds() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust project", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "rust feature", "backend");
            insert_session_with_notes(conn, "s1", "p1", "rust notes");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![
                conductor_core::ENTITY_KIND_PROJECT.to_string(),
                conductor_core::ENTITY_KIND_FEATURE.to_string(),
            ]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        // Sessions should not appear
        assert!(
            results.iter().all(|r| r.entity_kind != conductor_core::ENTITY_KIND_SESSION),
            "Session results should be excluded when not in entity_kinds"
        );
        // Projects and features should appear
        let project_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT).count();
        let feature_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_FEATURE).count();
        assert_eq!(project_count, 1);
        assert_eq!(feature_count, 1);
    }

    #[test]
    fn search_global_empty_entity_kinds_searches_all() {
        // An empty Vec in entity_kinds means search all (same as None)
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust project", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "rust feature", "backend");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![]), // empty = search all
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        let project_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT).count();
        let feature_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_FEATURE).count();
        assert_eq!(project_count, 1, "Empty entity_kinds should search all, including projects");
        assert_eq!(feature_count, 1, "Empty entity_kinds should search all, including features");
    }

    // --- source_alias filter ---

    #[test]
    fn search_global_source_alias_filter_skips_other_dbs() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust project", "rust");
        });
        let pool = ConnectionPool::new();
        let db_conn = pool.open_database(db.path()).unwrap();
        let real_alias = db_conn.alias.clone();

        // With the real alias, should find the project
        let filters_real = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: Some(real_alias.clone()),
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results_real = search_global(&pool, &filters_real).unwrap();
        let project_count = results_real.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT).count();
        assert_eq!(project_count, 1, "Should find project with correct alias");

        // With a wrong alias, should return empty
        let filters_wrong = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: Some("definitely-nonexistent-alias-xyz".to_string()),
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results_wrong = search_global(&pool, &filters_wrong).unwrap();
        assert!(results_wrong.is_empty(), "Should return empty with wrong source alias");
    }

    // --- per_entity_limit ---

    #[test]
    fn search_global_per_entity_limit_respected() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            for i in 0..20 {
                insert_project(conn, &format!("p{i}"), "rust project", "rust");
            }
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_PROJECT.to_string()]),
            per_entity_limit: Some(5),
        };
        let results = search_global(&pool, &filters).unwrap();
        let project_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT).count();
        assert!(project_count <= 5, "per_entity_limit=5 should cap project results at 5, got {project_count}");
    }

    #[test]
    fn search_global_default_per_entity_limit_is_ten() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            for i in 0..15 {
                insert_project(conn, &format!("p{i}"), "rust project", "rust");
            }
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_PROJECT.to_string()]),
            per_entity_limit: None, // should default to 10
        };
        let results = search_global(&pool, &filters).unwrap();
        let project_count = results.iter().filter(|r| r.entity_kind == conductor_core::ENTITY_KIND_PROJECT).count();
        assert!(project_count <= 10, "Default per_entity_limit should be 10, got {project_count}");
        assert_eq!(project_count, 10, "Should return exactly 10 when there are 15 and limit is 10");
    }

    // --- Result structure correctness ---

    #[test]
    fn search_global_result_has_correct_fields() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-123", "rust conductor", "rust");
        });
        let pool = ConnectionPool::new();
        let db_conn = pool.open_database(db.path()).unwrap();
        let real_alias = db_conn.alias.clone();

        let filters = GlobalSearchFilters {
            query: "conductor".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_PROJECT.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);

        let r = &results[0];
        assert_eq!(r.entity_kind, conductor_core::ENTITY_KIND_PROJECT);
        assert_eq!(r.search_method, "like");
        assert_eq!(r.rank, 0.0, "LIKE-based results should have rank 0.0");
        assert_eq!(r.source_alias, real_alias);
        // id should be composite: alias:proj-123
        assert!(r.id.ends_with(":proj-123"), "id should be composite alias:id, got: {}", r.id);
        assert!(r.id.contains(':'));
        // entity should be a JSON object
        assert!(r.entity.is_object(), "entity should be a JSON object");
    }

    #[test]
    fn search_global_result_serializes_entity_kind_field() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "conductor", "rust");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "conductor".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_PROJECT.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);

        let json = serde_json::to_string(&results[0]).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        // GlobalSearchResult uses renamed fields
        assert!(v.get("_entityKind").is_some(), "_entityKind key missing");
        assert_eq!(v["_entityKind"], conductor_core::ENTITY_KIND_PROJECT);
        assert!(v.get("_rank").is_some(), "_rank key missing");
        assert!(v.get("_searchMethod").is_some(), "_searchMethod key missing");
        assert!(v.get("_id").is_some(), "_id key missing");
        assert!(v.get("_sourceDb").is_some(), "_sourceDb key missing");
        assert!(v.get("_sourceAlias").is_some(), "_sourceAlias key missing");
        assert!(v.get("entity").is_some(), "entity key missing");
    }

    #[test]
    fn search_global_feature_result_entity_contains_agg_project_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "global search feature", "backend");
        });
        let pool = ConnectionPool::new();
        let db_conn = pool.open_database(db.path()).unwrap();
        let real_alias = db_conn.alias.clone();

        let filters = GlobalSearchFilters {
            query: "global search".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_FEATURE.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);

        let entity = &results[0].entity;
        assert!(entity.is_object(), "entity should be a JSON object");

        // AggregatedFeature._projectId should be alias:p1
        let agg_project_id = entity.get("_projectId").expect("_projectId missing from feature entity");
        let expected_agg_proj = format!("{real_alias}:p1");
        assert_eq!(agg_project_id.as_str().unwrap(), expected_agg_proj);
    }

    #[test]
    fn search_global_error_result_entity_contains_agg_feature_and_session_ids() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "some feature", "backend");
            insert_session(conn, "s1", "p1", "active");
            insert_feature_error_with_msg(conn, "e1", "f1", "s1", "compilation failure");
        });
        let pool = ConnectionPool::new();
        let db_conn = pool.open_database(db.path()).unwrap();
        let real_alias = db_conn.alias.clone();

        let filters = GlobalSearchFilters {
            query: "compilation".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_ERROR.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);

        let entity = &results[0].entity;
        let agg_feature_id = entity.get("_featureId").expect("_featureId missing from error entity");
        let agg_session_id = entity.get("_sessionId").expect("_sessionId missing from error entity");

        assert_eq!(agg_feature_id.as_str().unwrap(), format!("{real_alias}:f1"));
        assert_eq!(agg_session_id.as_str().unwrap(), format!("{real_alias}:s1"));
    }

    #[test]
    fn search_global_session_result_entity_contains_agg_project_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_session_with_notes(conn, "s1", "p1", "global search session notes");
        });
        let pool = ConnectionPool::new();
        let db_conn = pool.open_database(db.path()).unwrap();
        let real_alias = db_conn.alias.clone();

        let filters = GlobalSearchFilters {
            query: "global search".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_SESSION.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1);

        let entity = &results[0].entity;
        let agg_project_id = entity.get("_projectId").expect("_projectId missing from session entity");
        assert_eq!(agg_project_id.as_str().unwrap(), format!("{real_alias}:p1"));
    }

    // --- Results sorted by rank (memories with FTS5 rank > 0 sort first) ---

    #[test]
    fn search_global_results_sorted_by_rank_descending() {
        // Add non-memory results (rank=0.0) alongside a memory to ensure sorting
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust stuff", "rust");
            insert_memory_v2_with_content(conn, "m1", None, "rust thing", "rust content", "general", 0.9);
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: None,
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();

        // Verify results are ordered rank descending (no rank should be > the previous)
        for i in 1..results.len() {
            assert!(
                results[i - 1].rank >= results[i].rank,
                "Results should be sorted by rank descending, but results[{}].rank ({}) < results[{}].rank ({})",
                i - 1,
                results[i - 1].rank,
                i,
                results[i].rank
            );
        }
    }

    // --- ENTITY_KIND constants have correct string values ---

    #[test]
    fn entity_kind_constants_have_correct_values() {
        assert_eq!(conductor_core::ENTITY_KIND_PROJECT, "project");
        assert_eq!(conductor_core::ENTITY_KIND_FEATURE, "feature");
        assert_eq!(conductor_core::ENTITY_KIND_MEMORY, "memory");
        assert_eq!(conductor_core::ENTITY_KIND_SESSION, "session");
        assert_eq!(conductor_core::ENTITY_KIND_ERROR, "error");
    }

    // --- GlobalSearchFilters serialization (camelCase keys) ---

    #[test]
    fn global_search_filters_serializes_camel_case() {
        let filters = GlobalSearchFilters {
            query: "test query".to_string(),
            source_alias: Some("local".to_string()),
            entity_kinds: Some(vec!["project".to_string(), "feature".to_string()]),
            per_entity_limit: Some(20),
        };
        let json = serde_json::to_string(&filters).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert!(v.get("query").is_some(), "query key missing");
        assert!(v.get("sourceAlias").is_some(), "sourceAlias key missing (should be camelCase)");
        assert!(v.get("entityKinds").is_some(), "entityKinds key missing (should be camelCase)");
        assert!(v.get("perEntityLimit").is_some(), "perEntityLimit key missing (should be camelCase)");
        assert_eq!(v["query"], "test query");
        assert_eq!(v["sourceAlias"], "local");
        assert_eq!(v["perEntityLimit"], 20);
        let kinds = v["entityKinds"].as_array().unwrap();
        assert_eq!(kinds.len(), 2);
    }

    #[test]
    fn global_search_filters_roundtrip() {
        let filters = GlobalSearchFilters {
            query: "search term".to_string(),
            source_alias: None,
            entity_kinds: Some(vec!["memory".to_string()]),
            per_entity_limit: Some(5),
        };
        let json = serde_json::to_string(&filters).unwrap();
        let restored: GlobalSearchFilters = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.query, "search term");
        assert!(restored.source_alias.is_none());
        assert_eq!(restored.entity_kinds, Some(vec!["memory".to_string()]));
        assert_eq!(restored.per_entity_limit, Some(5));
    }

    // --- GlobalSearchResult serialization ---

    #[test]
    fn global_search_result_serializes_renamed_fields() {
        let result = GlobalSearchResult {
            entity_kind: "project".to_string(),
            rank: 1.5,
            search_method: "fts5".to_string(),
            id: "alias:proj-1".to_string(),
            source_db: "/path/to/db".to_string(),
            source_alias: "myalias".to_string(),
            entity: serde_json::json!({"name": "Test Project"}),
        };
        let json = serde_json::to_string(&result).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(v["_entityKind"], "project");
        assert_eq!(v["_rank"], 1.5);
        assert_eq!(v["_searchMethod"], "fts5");
        assert_eq!(v["_id"], "alias:proj-1");
        assert_eq!(v["_sourceDb"], "/path/to/db");
        assert_eq!(v["_sourceAlias"], "myalias");
        assert!(v.get("entity").is_some());
    }

    #[test]
    fn global_search_result_roundtrip() {
        let result = GlobalSearchResult {
            entity_kind: conductor_core::ENTITY_KIND_MEMORY.to_string(),
            rank: 2.7,
            search_method: "like".to_string(),
            id: "alias:mem-abc".to_string(),
            source_db: "/data/db.sqlite".to_string(),
            source_alias: "alias".to_string(),
            entity: serde_json::json!({"id": "mem-abc", "name": "some memory"}),
        };
        let json = serde_json::to_string(&result).unwrap();
        let restored: GlobalSearchResult = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.entity_kind, conductor_core::ENTITY_KIND_MEMORY);
        assert_eq!(restored.rank, 2.7);
        assert_eq!(restored.search_method, "like");
        assert_eq!(restored.id, "alias:mem-abc");
        assert_eq!(restored.source_alias, "alias");
    }

    // --- V1 DB: search_global still works (no FTS5 tables) ---

    #[test]
    fn search_global_works_on_v1_db() {
        // V1 DBs have memories with integer importance and no FTS table
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "rust v1 project", "rust");
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_PROJECT.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1, "V1 DB should return project results");
        assert_eq!(results[0].entity_kind, conductor_core::ENTITY_KIND_PROJECT);
    }

    // --- Feature category also matched ---

    #[test]
    fn search_global_feature_matched_by_category() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            // category matches query, description does not
            conn.execute(
                "INSERT INTO features (id, project_id, category, phase, description, status) VALUES ('f1', 'p1', 'rust-backend', 1, 'generic description', 'pending')",
                [],
            )
            .unwrap();
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "rust-backend".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_FEATURE.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1, "Feature should be found by category match");
    }

    // --- Error matched by stack_trace ---

    #[test]
    fn search_global_error_matched_by_stack_trace() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "MyProject", "rust");
            insert_feature_with_desc(conn, "f1", "p1", "feature", "backend");
            insert_session(conn, "s1", "p1", "active");
            // Insert error with stack trace but generic error message
            conn.execute(
                "INSERT INTO feature_errors (id, feature_id, session_id, error, error_type, stack_trace, attempt_number, created_at) VALUES ('e1', 'f1', 's1', 'generic error', 'other', 'at main::special_function line 42', 1, 1000)",
                [],
            ).unwrap();
        });
        let pool = open_pool(&db);
        let filters = GlobalSearchFilters {
            query: "special_function".to_string(),
            source_alias: None,
            entity_kinds: Some(vec![conductor_core::ENTITY_KIND_ERROR.to_string()]),
            per_entity_limit: None,
        };
        let results = search_global(&pool, &filters).unwrap();
        assert_eq!(results.len(), 1, "Error should be found by stack_trace match");
    }

    // =========================================================
    // QUERY_ACTIVITY_FEED TESTS
    // =========================================================

    // ---- Helpers specific to activity feed ----

    /// Insert a commit with a specific created_at timestamp
    fn insert_commit_with_ts(conn: &Connection, id: &str, feature_id: &str, session_id: &str, hash: &str, ts: i64) {
        conn.execute(
            "INSERT INTO commits (id, feature_id, session_id, commit_hash, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![id, feature_id, session_id, hash, ts],
        ).unwrap();
    }

    /// Insert a handoff with a specific created_at timestamp
    fn insert_handoff_with_ts(conn: &Connection, id: &str, project_id: &str, session_id: &str, ts: i64) {
        conn.execute(
            "INSERT INTO handoffs (id, project_id, session_id, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![id, project_id, session_id, ts],
        ).unwrap();
    }

    /// Insert a feature_error with a specific created_at timestamp
    fn insert_feature_error_with_ts(conn: &Connection, id: &str, feature_id: &str, session_id: &str, ts: i64) {
        conn.execute(
            "INSERT INTO feature_errors (id, feature_id, session_id, error, error_type, attempt_number, created_at) VALUES (?1, ?2, ?3, 'err', 'other', 1, ?4)",
            rusqlite::params![id, feature_id, session_id, ts],
        ).unwrap();
    }

    /// Insert a quality_reflection with a specific created_at timestamp
    fn insert_quality_reflection_with_ts(conn: &Connection, id: &str, project_id: &str, ts: i64) {
        conn.execute(
            "INSERT INTO quality_reflections (id, project_id, reflection_type, resolved, created_at) VALUES (?1, ?2, 'feature_complete', 0, ?3)",
            rusqlite::params![id, project_id, ts],
        ).unwrap();
    }

    /// Insert a session with a specific started_at timestamp
    fn insert_session_with_ts(conn: &Connection, id: &str, project_id: &str, ts: i64) {
        conn.execute(
            "INSERT INTO sessions (id, project_id, session_number, status, is_initializer, started_at) VALUES (?1, ?2, 1, 'active', 0, ?3)",
            rusqlite::params![id, project_id, ts],
        ).unwrap();
    }

    /// Insert a feature with a specific updated_at timestamp
    fn insert_feature_with_ts(conn: &Connection, id: &str, project_id: &str, ts: i64) {
        conn.execute(
            "INSERT INTO features (id, project_id, category, phase, description, status, updated_at) VALUES (?1, ?2, 'general', 1, 'desc', 'pending', ?3)",
            rusqlite::params![id, project_id, ts],
        ).unwrap();
    }

    // ---- Empty pool / empty DB ----

    #[test]
    fn query_activity_feed_empty_pool_returns_empty_page() {
        let pool = ConnectionPool::new();
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        assert!(page.items.is_empty());
        assert!(!page.has_more);
        assert!(page.next_cursor.is_none());
    }

    #[test]
    fn query_activity_feed_empty_db_returns_empty_page() {
        let db = create_v2_db();
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        assert!(page.items.is_empty());
        assert!(!page.has_more);
        assert!(page.next_cursor.is_none());
    }

    // ---- Single entity types appear in feed ----

    #[test]
    fn query_activity_feed_includes_commits() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        assert!(!page.items.is_empty(), "Expected commits in feed");
        let found = page.items.iter().any(|item| matches!(item, ActivityItem::Commit(_)));
        assert!(found, "No Commit item in feed");
    }

    #[test]
    fn query_activity_feed_skips_rows_with_null_session_id() {
        let db = create_pre_v1_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            conn.execute(
                "INSERT INTO handoffs (id, project_id, session_id, created_at) VALUES ('h-null', 'p1', NULL, 1000)",
                [],
            )
            .unwrap();
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let found_null_handoff = page.items.iter().any(|item| {
            matches!(item, ActivityItem::Handoff(h) if h.id == "h-null")
        });
        assert!(!found_null_handoff, "NULL-session handoff should be skipped");
    }

    #[test]
    fn query_activity_feed_includes_handoffs() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session(conn, "s1", "p1", "active");
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 2000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let found = page.items.iter().any(|item| matches!(item, ActivityItem::Handoff(_)));
        assert!(found, "No Handoff item in feed");
    }

    #[test]
    fn query_activity_feed_includes_feature_errors() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "failed");
            insert_session(conn, "s1", "p1", "active");
            insert_feature_error_with_ts(conn, "e1", "f1", "s1", 3000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let found = page.items.iter().any(|item| matches!(item, ActivityItem::FeatureError(_)));
        assert!(found, "No FeatureError item in feed");
    }

    #[test]
    fn query_activity_feed_includes_quality_reflections() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_quality_reflection_with_ts(conn, "qr1", "p1", 4000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let found = page.items.iter().any(|item| matches!(item, ActivityItem::QualityReflection(_)));
        assert!(found, "No QualityReflection item in feed");
    }

    #[test]
    fn query_activity_feed_includes_sessions_with_started_at() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session_with_ts(conn, "s1", "p1", 5000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let found = page.items.iter().any(|item| matches!(item, ActivityItem::Session(_)));
        assert!(found, "No Session item in feed");
    }

    #[test]
    fn query_activity_feed_includes_features_with_updated_at() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature_with_ts(conn, "f1", "p1", 6000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let found = page.items.iter().any(|item| matches!(item, ActivityItem::Feature(_)));
        assert!(found, "No Feature item in feed");
    }

    #[test]
    fn query_activity_feed_session_without_started_at_excluded() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            // Session inserted with no started_at
            conn.execute(
                "INSERT INTO sessions (id, project_id, session_number, status, is_initializer) VALUES ('s1', 'p1', 1, 'pending', 0)",
                [],
            ).unwrap();
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let session_found = page.items.iter().any(|item| matches!(item, ActivityItem::Session(_)));
        assert!(!session_found, "Session without started_at should not appear in feed");
    }

    #[test]
    fn query_activity_feed_feature_without_updated_at_excluded() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            // Feature inserted without updated_at (NULL)
            conn.execute(
                "INSERT INTO features (id, project_id, category, phase, description, status) VALUES ('f1', 'p1', 'general', 1, 'desc', 'pending')",
                [],
            ).unwrap();
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let feature_found = page.items.iter().any(|item| matches!(item, ActivityItem::Feature(_)));
        assert!(!feature_found, "Feature without updated_at should not appear in feed");
    }

    // ---- Multi-entity merge sort by timestamp DESC ----

    #[test]
    fn query_activity_feed_sorted_by_timestamp_descending() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            // Insert entities at different timestamps
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 3000);
            insert_quality_reflection_with_ts(conn, "qr1", "p1", 2000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();

        // Results should be sorted by timestamp DESC
        let timestamps: Vec<i64> = page.items.iter().map(|i| i.activity_timestamp()).collect();
        for i in 1..timestamps.len() {
            assert!(
                timestamps[i - 1] >= timestamps[i],
                "Items not sorted DESC: timestamps[{}]={} < timestamps[{}]={}",
                i - 1, timestamps[i - 1], i, timestamps[i]
            );
        }
        // Verify highest timestamp is first
        assert_eq!(timestamps[0], 3000, "Handoff (ts=3000) should be first");
    }

    #[test]
    fn query_activity_feed_tiebreaker_by_meta_id_asc() {
        // Two commits at same timestamp — should be ordered by meta_id ASC
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c-zzz", "f1", "s1", "aaa", 1000);
            insert_commit_with_ts(conn, "c-aaa", "f1", "s1", "bbb", 1000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert_eq!(page.items.len(), 2);
        // meta_id is "alias:c-aaa" and "alias:c-zzz"; "alias:c-aaa" < "alias:c-zzz"
        let first_id = page.items[0].activity_meta_id().to_string();
        let second_id = page.items[1].activity_meta_id().to_string();
        assert!(first_id < second_id, "First item meta_id ({first_id}) should be < second ({second_id})");
    }

    // ---- Pagination: limit and has_more ----

    #[test]
    fn query_activity_feed_default_limit_20() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            // Insert 25 commits so we exceed default limit of 20
            for i in 0..25_i64 {
                insert_commit_with_ts(conn, &format!("c{i:03}"), "f1", "s1", &format!("hash{i}"), 1000 + i);
            }
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        // Default limit is 20
        assert_eq!(page.items.len(), 20, "Default limit should be 20");
        assert!(page.has_more, "has_more should be true when 25 items exist");
        assert!(page.next_cursor.is_some(), "next_cursor should be set when has_more");
    }

    #[test]
    fn query_activity_feed_custom_limit_respected() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            for i in 0..10_i64 {
                insert_commit_with_ts(conn, &format!("c{i:02}"), "f1", "s1", &format!("hash{i}"), 1000 + i);
            }
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            limit: Some(3),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert_eq!(page.items.len(), 3);
        assert!(page.has_more);
    }

    #[test]
    fn query_activity_feed_no_more_when_all_fit() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_commit_with_ts(conn, "c2", "f1", "s1", "def", 2000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            limit: Some(10),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert_eq!(page.items.len(), 2);
        assert!(!page.has_more, "has_more should be false when all items fit");
        assert!(page.next_cursor.is_none(), "next_cursor should be None when no more");
    }

    #[test]
    fn query_activity_feed_limit_max_capped_at_1000() {
        // Even with a very large limit value, results won't exceed 1000
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            for i in 0..5_i64 {
                insert_commit_with_ts(conn, &format!("c{i}"), "f1", "s1", &format!("hash{i}"), i);
            }
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            limit: Some(999_999),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        // Should return all 5 (less than 1000 max)
        assert_eq!(page.items.len(), 5);
        assert!(!page.has_more);
    }

    #[test]
    fn query_activity_feed_limit_min_clamped_to_1() {
        // Limit of 0 should be clamped to 1
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_commit_with_ts(conn, "c2", "f1", "s1", "def", 2000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            limit: Some(0),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert_eq!(page.items.len(), 1, "Limit 0 should be clamped to 1");
        assert!(page.has_more, "has_more should be true when more items exist");
    }

    // ---- Cursor-based pagination ----

    #[test]
    fn query_activity_feed_cursor_pagination_returns_next_page() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            // 5 commits at distinct timestamps
            for i in 0..5_i64 {
                insert_commit_with_ts(conn, &format!("c{i:02}"), "f1", "s1", &format!("h{i}"), 1000 + i);
            }
        });
        let pool = open_pool(&db);

        // Page 1: limit=2
        let p1 = query_activity_feed(&pool, &ActivityFeedFilters {
            limit: Some(2),
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(p1.items.len(), 2);
        assert!(p1.has_more);
        let cursor = p1.next_cursor.clone().expect("next_cursor must be set");

        // Page 2: use cursor
        let p2 = query_activity_feed(&pool, &ActivityFeedFilters {
            limit: Some(2),
            entity_kinds: Some(vec!["commit".to_string()]),
            cursor: Some(cursor),
            ..Default::default()
        }).unwrap();
        assert_eq!(p2.items.len(), 2);

        // Page 1 and Page 2 items should be disjoint (no duplicate meta_ids)
        let p1_ids: std::collections::HashSet<&str> = p1.items.iter()
            .map(|i| i.activity_meta_id())
            .collect();
        let p2_ids: std::collections::HashSet<&str> = p2.items.iter()
            .map(|i| i.activity_meta_id())
            .collect();
        assert!(p1_ids.is_disjoint(&p2_ids), "Pages should have disjoint items");
    }

    #[test]
    fn query_activity_feed_cursor_last_page_has_more_false() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            for i in 0..3_i64 {
                insert_commit_with_ts(conn, &format!("c{i}"), "f1", "s1", &format!("h{i}"), 1000 + i);
            }
        });
        let pool = open_pool(&db);

        let p1 = query_activity_feed(&pool, &ActivityFeedFilters {
            limit: Some(2),
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert!(p1.has_more);
        let cursor = p1.next_cursor.unwrap();

        let p2 = query_activity_feed(&pool, &ActivityFeedFilters {
            limit: Some(2),
            entity_kinds: Some(vec!["commit".to_string()]),
            cursor: Some(cursor),
            ..Default::default()
        }).unwrap();
        assert_eq!(p2.items.len(), 1, "Last page should have 1 remaining item");
        assert!(!p2.has_more, "Last page has_more should be false");
        assert!(p2.next_cursor.is_none(), "Last page next_cursor should be None");
    }

    #[test]
    fn query_activity_feed_next_cursor_points_to_last_item_on_page() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            for i in 0..5_i64 {
                insert_commit_with_ts(conn, &format!("c{i:02}"), "f1", "s1", &format!("h{i}"), 2000 - i);
            }
        });
        let pool = open_pool(&db);

        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            limit: Some(3),
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert!(page.has_more);
        let cursor = page.next_cursor.as_ref().unwrap();
        // The cursor should encode the timestamp of the last item on this page
        let last_item = page.items.last().unwrap();
        let expected_cursor = conductor_core::encode_activity_cursor(
            last_item.activity_timestamp(),
            last_item.activity_meta_id(),
        );
        assert_eq!(cursor, &expected_cursor, "next_cursor should encode last item on page");
    }

    #[test]
    fn query_activity_feed_all_pages_cover_all_items() {
        // Exhaustively paginate and collect all items
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            for i in 0..7_i64 {
                insert_commit_with_ts(conn, &format!("c{i:02}"), "f1", "s1", &format!("h{i}"), 1000 + i);
            }
        });
        let pool = open_pool(&db);

        let mut all_ids: Vec<String> = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let page = query_activity_feed(&pool, &ActivityFeedFilters {
                limit: Some(3),
                entity_kinds: Some(vec!["commit".to_string()]),
                cursor: cursor.clone(),
                ..Default::default()
            }).unwrap();
            for item in &page.items {
                all_ids.push(item.activity_meta_id().to_string());
            }
            if !page.has_more {
                break;
            }
            cursor = page.next_cursor;
        }

        assert_eq!(all_ids.len(), 7, "Should have collected all 7 items across pages");
        // No duplicates
        let unique_ids: std::collections::HashSet<&str> = all_ids.iter().map(|s| s.as_str()).collect();
        assert_eq!(unique_ids.len(), 7, "Should have no duplicate items across pages");
    }

    // ---- entity_kinds filter ----

    #[test]
    fn query_activity_feed_entity_kinds_commits_only() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 2000);
            insert_quality_reflection_with_ts(conn, "qr1", "p1", 3000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert!(!page.items.is_empty(), "Expected commits in result");
        for item in &page.items {
            assert!(matches!(item, ActivityItem::Commit(_)), "Only commits expected, got other kind");
        }
    }

    #[test]
    fn query_activity_feed_entity_kinds_handoffs_only() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 2000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            entity_kinds: Some(vec!["handoff".to_string()]),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert!(!page.items.is_empty());
        for item in &page.items {
            assert!(matches!(item, ActivityItem::Handoff(_)), "Only handoffs expected");
        }
    }

    #[test]
    fn query_activity_feed_entity_kinds_multiple_kinds_allowed() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 2000);
            insert_quality_reflection_with_ts(conn, "qr1", "p1", 3000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string(), "handoff".to_string()]),
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        assert_eq!(page.items.len(), 2, "Expected commit and handoff only");
        let has_commit = page.items.iter().any(|i| matches!(i, ActivityItem::Commit(_)));
        let has_handoff = page.items.iter().any(|i| matches!(i, ActivityItem::Handoff(_)));
        let has_qr = page.items.iter().any(|i| matches!(i, ActivityItem::QualityReflection(_)));
        assert!(has_commit);
        assert!(has_handoff);
        assert!(!has_qr, "quality_reflection should not appear when not in entity_kinds");
    }

    #[test]
    fn query_activity_feed_empty_entity_kinds_returns_all() {
        // Empty vec means "all kinds"
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 2000);
        });
        let pool = open_pool(&db);
        let filters = ActivityFeedFilters {
            entity_kinds: Some(vec![]), // empty = all
            ..Default::default()
        };
        let page = query_activity_feed(&pool, &filters).unwrap();
        // Should see both commit and handoff
        let has_commit = page.items.iter().any(|i| matches!(i, ActivityItem::Commit(_)));
        let has_handoff = page.items.iter().any(|i| matches!(i, ActivityItem::Handoff(_)));
        assert!(has_commit, "commit should be present with empty entity_kinds");
        assert!(has_handoff, "handoff should be present with empty entity_kinds");
    }

    #[test]
    fn query_activity_feed_none_entity_kinds_returns_all() {
        // None means "all kinds" (default)
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
            insert_handoff_with_ts(conn, "h1", "p1", "s1", 2000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters::default()).unwrap();
        let has_commit = page.items.iter().any(|i| matches!(i, ActivityItem::Commit(_)));
        let has_handoff = page.items.iter().any(|i| matches!(i, ActivityItem::Handoff(_)));
        assert!(has_commit);
        assert!(has_handoff);
    }

    // ---- source_alias filter ----

    #[test]
    fn query_activity_feed_source_alias_filter_skips_other_dbs() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
        });
        let pool = ConnectionPool::new();
        let db_conn = pool.open_database(db.path()).unwrap();
        let real_alias = db_conn.alias.clone();

        // Filter with real alias — should return the commit
        let page_real = query_activity_feed(&pool, &ActivityFeedFilters {
            source_alias: Some(real_alias),
            ..Default::default()
        }).unwrap();
        assert!(!page_real.items.is_empty(), "Expected items with correct alias");

        // Filter with non-existent alias — should return empty
        let page_none = query_activity_feed(&pool, &ActivityFeedFilters {
            source_alias: Some("nonexistent-alias-xyz".to_string()),
            ..Default::default()
        }).unwrap();
        assert!(page_none.items.is_empty(), "Expected empty with wrong alias");
    }

    // ---- project_id filter ----

    #[test]
    fn query_activity_feed_project_id_filter_restricts_commits() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_feature(conn, "f1", "proj-a", "pending");
            insert_feature(conn, "f2", "proj-b", "pending");
            insert_session(conn, "s1", "proj-a", "active");
            insert_session(conn, "s2", "proj-b", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "aaa", 1000);
            insert_commit_with_ts(conn, "c2", "f2", "s2", "bbb", 2000);
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-a");

        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            project_id: Some(composite_pid),
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(page.items.len(), 1, "Expected only commits for proj-a");
        if let ActivityItem::Commit(c) = &page.items[0] {
            assert_eq!(c.id, "c1");
        } else {
            panic!("Expected commit");
        }
    }

    #[test]
    fn query_activity_feed_project_id_filter_restricts_handoffs() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "proj-a", "Project A", "rust");
            insert_project(conn, "proj-b", "Project B", "rust");
            insert_session(conn, "s1", "proj-a", "active");
            insert_session(conn, "s2", "proj-b", "active");
            insert_handoff_with_ts(conn, "h1", "proj-a", "s1", 1000);
            insert_handoff_with_ts(conn, "h2", "proj-b", "s2", 2000);
        });
        let pool = open_pool(&db);
        let alias = pool.get_active_databases()[0].alias.clone();
        let composite_pid = make_composite_id(&alias, "proj-b");

        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            project_id: Some(composite_pid),
            entity_kinds: Some(vec!["handoff".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(page.items.len(), 1, "Expected only handoffs for proj-b");
        if let ActivityItem::Handoff(h) = &page.items[0] {
            assert_eq!(h.id, "h2");
        } else {
            panic!("Expected handoff");
        }
    }

    #[test]
    fn query_activity_feed_wrong_alias_project_id_returns_empty() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
        });
        let pool = open_pool(&db);
        // Use wrong alias in composite project_id
        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            project_id: Some("wrong-alias:p1".to_string()),
            ..Default::default()
        }).unwrap();
        assert!(page.items.is_empty(), "Wrong alias should produce empty result");
    }

    // ---- V1 DB: commits, feature_errors excluded (schema V2 only) ----

    #[test]
    fn query_activity_feed_v1_db_skips_commits_and_feature_errors() {
        let db = create_v1_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session_with_ts(conn, "s1", "p1", 1000);
            // Insert a commit and feature_error (tables exist in V1 schema we created)
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 2000);
            insert_feature_error_with_ts(conn, "e1", "f1", "s1", 3000);
        });
        let pool = open_pool(&db);
        // V1 DB: collect_commits_for_feed returns empty when schema != V2
        // V1 DB: collect_feature_errors_for_feed returns empty when schema != V2
        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string(), "feature_error".to_string()]),
            ..Default::default()
        }).unwrap();
        // V1 DBs skip commits and feature_errors — result should be empty
        assert!(page.items.is_empty(), "V1 DB should produce no commits or feature_errors");
    }

    // ---- Multi-database: merge across DBs ----

    #[test]
    fn query_activity_feed_merges_across_multiple_dbs() {
        let db1 = create_v2_db();
        let db2 = create_v2_db();
        with_write_conn(&db1, |conn| {
            insert_project(conn, "p1", "Project1", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "aaa", 1000);
        });
        with_write_conn(&db2, |conn| {
            insert_project(conn, "p2", "Project2", "rust");
            insert_feature(conn, "f2", "p2", "pending");
            insert_session(conn, "s2", "p2", "active");
            insert_commit_with_ts(conn, "c2", "f2", "s2", "bbb", 2000);
        });
        let pool = ConnectionPool::new();
        pool.open_database(db1.path()).unwrap();
        pool.open_database(db2.path()).unwrap();

        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(page.items.len(), 2, "Expected commits from both DBs");

        // Should be ordered timestamp DESC (c2 at 2000 first, c1 at 1000 second)
        assert_eq!(page.items[0].activity_timestamp(), 2000);
        assert_eq!(page.items[1].activity_timestamp(), 1000);
    }

    // ---- ActivityItem serde tag in feed output ----

    #[test]
    fn query_activity_feed_items_serialize_with_kind_tag() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "c1", "f1", "s1", "abc", 1000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(page.items.len(), 1);
        let json = serde_json::to_string(&page.items[0]).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "commit", "ActivityItem must serialize _kind tag");
        assert!(v.get("_id").is_some(), "_id meta field should be present");
        assert!(v.get("commit_hash").is_some(), "commit_hash should be present");
    }

    #[test]
    fn query_activity_feed_page_serializes_correctly() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            for i in 0..3_i64 {
                insert_commit_with_ts(conn, &format!("c{i}"), "f1", "s1", &format!("h{i}"), 1000 + i);
            }
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            limit: Some(2),
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        let json = serde_json::to_string(&page).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("items").is_some(), "items key missing");
        assert!(v.get("nextCursor").is_some(), "nextCursor key missing (camelCase)");
        assert!(v.get("hasMore").is_some(), "hasMore key missing (camelCase)");
        assert_eq!(v["hasMore"], true);
        assert_eq!(v["items"].as_array().unwrap().len(), 2);
    }

    // ---- meta_id format in feed items ----

    #[test]
    fn query_activity_feed_commit_has_correct_meta_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_feature(conn, "f1", "p1", "pending");
            insert_session(conn, "s1", "p1", "active");
            insert_commit_with_ts(conn, "commit-uuid", "f1", "s1", "abc", 1000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            entity_kinds: Some(vec!["commit".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(page.items.len(), 1);
        let meta_id = page.items[0].activity_meta_id();
        assert!(meta_id.ends_with(":commit-uuid"), "meta_id should end with :commit-uuid, got: {meta_id}");
        assert!(meta_id.contains(':'), "meta_id must be composite alias:id");
    }

    #[test]
    fn query_activity_feed_session_has_correct_meta_id() {
        let db = create_v2_db();
        with_write_conn(&db, |conn| {
            insert_project(conn, "p1", "Project", "rust");
            insert_session_with_ts(conn, "sess-uuid", "p1", 5000);
        });
        let pool = open_pool(&db);
        let page = query_activity_feed(&pool, &ActivityFeedFilters {
            entity_kinds: Some(vec!["session".to_string()]),
            ..Default::default()
        }).unwrap();
        assert_eq!(page.items.len(), 1);
        let meta_id = page.items[0].activity_meta_id();
        assert!(meta_id.ends_with(":sess-uuid"), "meta_id: {meta_id}");
    }
}
