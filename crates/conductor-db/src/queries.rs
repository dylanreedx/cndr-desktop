use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::ToSql;

use conductor_core::{
    AggregatedCommit, AggregatedFeature, AggregatedFeatureError, AggregatedHandoff,
    AggregatedMemory, AggregatedMemoryAssociation, AggregatedProject, AggregatedQualityReflection,
    AggregatedSession, CommitFilters, ErrorType, FeatureErrorFilters, FeatureFilters,
    FeatureStatus, HandoffFilters, MemoryAssociationFilters, MemoryFilters, MemoryRelation,
    ProjectFilters, QualityFilters, ReflectionType, SessionFilters, SessionStatus,
    get_effective_session_status, make_composite_id, parse_composite_id,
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
        let mut sql = format!(
            "SELECT id, project_id, category, phase, description, steps, depends_on, status, priority, attempt_count, last_error, updated_at, session_id, commit_hash, archive_reason FROM features{where_clause}"
        );

        if let Some(limit) = filters.limit {
            sql.push_str(&format!(" LIMIT {limit}"));
            if let Some(offset) = filters.offset {
                sql.push_str(&format!(" OFFSET {offset}"));
            }
        }

        db.with_conn(|conn| {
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
                conditions.push("importance >= ?".to_string());
                params.push(Box::new(min_imp));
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
                let min_int = (min_imp * 10.0) as i64;
                conditions.push("importance >= ?".to_string());
                params.push(Box::new(min_int));
            }
        }

        let where_clause = build_where(&conditions);

        let (sql, row_is_v2) = if is_v2 {
            (
                format!(
                    "SELECT id, project_id, name, content, tags, memory_type, importance, access_count, created_at, last_accessed_at FROM memories{where_clause}"
                ),
                true,
            )
        } else {
            (
                format!(
                    "SELECT id, project_id, name, content, importance FROM memories{where_clause}"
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
// 5. QUERY MEMORY ASSOCIATIONS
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
                    let session_id: String = row.get(2)?;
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
                    let session_id: String = row.get(2)?;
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
                let (id, feature_id, session_id, commit_hash, message, files_changed, created_at) =
                    row?;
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
                    let session_id: String = row.get(2)?;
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
