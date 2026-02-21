use std::collections::HashMap;

use serde::{Deserialize, Serialize};

// ===================
// ENUMS
// ===================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Pending,
    Active,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureStatus {
    Pending,
    InProgress,
    Passed,
    Failed,
    Blocked,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryRelation {
    Updates,
    Contradicts,
    RelatedTo,
    PartOf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorType {
    TestFailure,
    BuildError,
    RuntimeError,
    Blocked,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReflectionType {
    FeatureComplete,
    SessionComplete,
    Handoff,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    Dark,
    System,
}

// ===================
// BASE ENTITY STRUCTS
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub project_type: String,
    pub workspace_path: Option<String>,
    pub depends_on: Option<String>, // JSON array string
    pub ready_threshold: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub project_id: String,
    pub session_number: i64,
    pub status: SessionStatus,
    pub is_initializer: i64, // 0 or 1 (SQLite)
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub progress_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub id: String,
    pub project_id: String,
    pub category: String,
    pub phase: i64,
    pub description: String,
    pub steps: Option<String>,     // JSON array
    pub depends_on: Option<String>, // JSON array
    pub status: FeatureStatus,
    pub priority: i64,
    pub attempt_count: i64,
    pub last_error: Option<String>,
    pub updated_at: Option<i64>,
    pub session_id: Option<String>,
    pub commit_hash: Option<String>,
    pub archive_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub project_id: Option<String>,
    pub name: String,
    pub content: String,
    pub tags: Option<String>,    // JSON array
    pub memory_type: String,     // open-ended: general, pattern, decision, etc.
    pub importance: f64,         // 0.0-1.0
    pub access_count: i64,
    pub created_at: i64,
    pub last_accessed_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryAssociation {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub relation: MemoryRelation,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Handoff {
    pub id: String,
    pub project_id: String,
    pub session_id: String,
    pub current_task: Option<String>,
    pub next_steps: Option<String>,     // JSON array
    pub blockers: Option<String>,       // JSON array
    pub files_modified: Option<String>, // JSON array
    pub git_commit: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commit {
    pub id: String,
    pub feature_id: String,
    pub session_id: String,
    pub commit_hash: String,
    pub message: Option<String>,
    pub files_changed: Option<String>, // JSON array
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureError {
    pub id: String,
    pub feature_id: String,
    pub session_id: String,
    pub error: String,
    pub error_type: ErrorType,
    pub stack_trace: Option<String>,
    pub attempt_number: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityReflection {
    pub id: String,
    pub project_id: String,
    pub feature_id: Option<String>,
    pub session_id: Option<String>,
    pub handoff_id: Option<String>,
    pub reflection_type: ReflectionType,
    pub shortcuts_taken: Option<String>,    // JSON array
    pub tests_skipped: Option<String>,      // JSON array
    pub tests_removed: Option<String>,      // JSON array
    pub known_limitations: Option<String>,  // JSON array
    pub deferred_work: Option<String>,      // JSON array
    pub technical_debt: Option<String>,     // JSON array
    pub resolved: i64,                      // 0 or 1 (SQLite)
    pub resolved_at: Option<i64>,
    pub resolved_notes: Option<String>,
    pub created_at: i64,
}

// ===================
// AGGREGATED STRUCTS (flat, with source metadata)
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedProject {
    // Base Project fields
    pub id: String,
    pub name: String,
    pub project_type: String,
    pub workspace_path: Option<String>,
    pub depends_on: Option<String>,
    pub ready_threshold: i64,
    pub created_at: i64,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_displayName")]
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedSession {
    // Base Session fields
    pub id: String,
    pub project_id: String,
    pub session_number: i64,
    pub status: SessionStatus,
    pub is_initializer: i64,
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub progress_notes: Option<String>,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_projectId")]
    pub agg_project_id: String,
    #[serde(rename = "_displayStatus", skip_serializing_if = "Option::is_none")]
    pub display_status: Option<SessionStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedFeature {
    // Base Feature fields
    pub id: String,
    pub project_id: String,
    pub category: String,
    pub phase: i64,
    pub description: String,
    pub steps: Option<String>,
    pub depends_on: Option<String>,
    pub status: FeatureStatus,
    pub priority: i64,
    pub attempt_count: i64,
    pub last_error: Option<String>,
    pub updated_at: Option<i64>,
    pub session_id: Option<String>,
    pub commit_hash: Option<String>,
    pub archive_reason: Option<String>,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_projectId")]
    pub agg_project_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMemory {
    // Base Memory fields
    pub id: String,
    pub project_id: Option<String>,
    pub name: String,
    pub content: String,
    pub tags: Option<String>,
    pub memory_type: String,
    pub importance: f64,
    pub access_count: i64,
    pub created_at: i64,
    pub last_accessed_at: Option<i64>,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_projectId")]
    pub agg_project_id: Option<String>,
    #[serde(rename = "_parsedTags")]
    pub parsed_tags: Vec<String>,
    #[serde(rename = "_effectiveImportance")]
    pub effective_importance: f64,
    #[serde(rename = "_isLegacy")]
    pub is_legacy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMemoryAssociation {
    // Base MemoryAssociation fields
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub relation: MemoryRelation,
    pub created_at: i64,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_sourceMemoryId")]
    pub source_memory_id: String,
    #[serde(rename = "_targetMemoryId")]
    pub target_memory_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedHandoff {
    // Base Handoff fields
    pub id: String,
    pub project_id: String,
    pub session_id: String,
    pub current_task: Option<String>,
    pub next_steps: Option<String>,
    pub blockers: Option<String>,
    pub files_modified: Option<String>,
    pub git_commit: Option<String>,
    pub created_at: i64,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_projectId")]
    pub agg_project_id: String,
    #[serde(rename = "_sessionId")]
    pub agg_session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedCommit {
    // Base Commit fields
    pub id: String,
    pub feature_id: String,
    pub session_id: String,
    pub commit_hash: String,
    pub message: Option<String>,
    pub files_changed: Option<String>,
    pub created_at: i64,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_featureId")]
    pub agg_feature_id: String,
    #[serde(rename = "_sessionId")]
    pub agg_session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedFeatureError {
    // Base FeatureError fields
    pub id: String,
    pub feature_id: String,
    pub session_id: String,
    pub error: String,
    pub error_type: ErrorType,
    pub stack_trace: Option<String>,
    pub attempt_number: i64,
    pub created_at: i64,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_featureId")]
    pub agg_feature_id: String,
    #[serde(rename = "_sessionId")]
    pub agg_session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedQualityReflection {
    // Base QualityReflection fields
    pub id: String,
    pub project_id: String,
    pub feature_id: Option<String>,
    pub session_id: Option<String>,
    pub handoff_id: Option<String>,
    pub reflection_type: ReflectionType,
    pub shortcuts_taken: Option<String>,
    pub tests_skipped: Option<String>,
    pub tests_removed: Option<String>,
    pub known_limitations: Option<String>,
    pub deferred_work: Option<String>,
    pub technical_debt: Option<String>,
    pub resolved: i64,
    pub resolved_at: Option<i64>,
    pub resolved_notes: Option<String>,
    pub created_at: i64,
    // SourceMeta fields
    #[serde(rename = "_id")]
    pub meta_id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    // Computed fields
    #[serde(rename = "_projectId")]
    pub agg_project_id: String,
    #[serde(rename = "_featureId", skip_serializing_if = "Option::is_none")]
    pub agg_feature_id: Option<String>,
    #[serde(rename = "_sessionId", skip_serializing_if = "Option::is_none")]
    pub agg_session_id: Option<String>,
}

// ===================
// DATABASE CONNECTION & SYNC STATE
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseConnection {
    pub path: String,
    pub alias: String,
    pub mtime: i64,
    pub project_count: i64,
    pub is_valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseMeta {
    pub path: String,
    pub alias: String,
    pub mtime: i64,
    pub last_checked: i64,
    pub project_count: i64,
    pub is_valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncState {
    pub databases: Vec<DatabaseMeta>,
    pub last_sync: i64,
    pub is_live_mode: bool,
    pub poll_interval: i64,
}

// ===================
// CACHE
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheEntry<T> {
    pub data: T,
    pub timestamp: i64,
    pub ttl: i64,
    pub invalidated_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheStats {
    pub size: i64,
    pub hits: i64,
    pub misses: i64,
    pub hit_rate: f64,
}

// ===================
// DASHBOARD STATS
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStats {
    pub total_projects: i64,
    pub total_features: i64,
    pub features_by_status: HashMap<String, i64>,
    pub total_sessions: i64,
    pub active_sessions: i64,
    pub total_memories: i64,
    pub memories_by_type: HashMap<String, i64>,
    pub total_associations: i64,
    pub avg_importance: f64,
    pub unresolved_issues: i64,
    pub database_count: i64,
}

// ===================
// FILTER TYPES
// ===================

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFilters {
    pub source_alias: Option<String>,
    pub project_type: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub status: Option<FeatureStatus>,
    pub include_archived: Option<bool>,
    pub phase: Option<i64>,
    pub category: Option<String>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SessionFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub status: Option<SessionStatus>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemoryFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub memory_type: Option<String>,
    pub min_importance: Option<f64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemoryAssociationFilters {
    pub source_alias: Option<String>,
    pub memory_id: Option<String>,
    pub relation: Option<MemoryRelation>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct QualityFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub include_resolved: Option<bool>,
    pub reflection_type: Option<ReflectionType>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HandoffFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub session_id: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CommitFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub session_id: Option<String>,
    pub feature_id: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FeatureErrorFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub session_id: Option<String>,
    pub feature_id: Option<String>,
    pub error_type: Option<ErrorType>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemorySearchFilters {
    pub query: String,
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySearchResult {
    #[serde(flatten)]
    pub memory: AggregatedMemory,
    #[serde(rename = "_rank")]
    pub rank: f64,
    #[serde(rename = "_searchMethod")]
    pub search_method: String,
}

// ===================
// GLOBAL SEARCH
// ===================

pub const ENTITY_KIND_PROJECT: &str = "project";
pub const ENTITY_KIND_FEATURE: &str = "feature";
pub const ENTITY_KIND_MEMORY: &str = "memory";
pub const ENTITY_KIND_SESSION: &str = "session";
pub const ENTITY_KIND_ERROR: &str = "error";
pub const ENTITY_KIND_HANDOFF: &str = "handoff";
pub const ENTITY_KIND_QUALITY_REFLECTION: &str = "quality_reflection";

// ===================
// ACTIVITY FEED
// ===================

/// A single item in the activity feed.  The `_kind` tag discriminates the variant.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "_kind", rename_all = "snake_case")]
pub enum ActivityItem {
    Commit(AggregatedCommit),
    Handoff(AggregatedHandoff),
    FeatureError(AggregatedFeatureError),
    QualityReflection(AggregatedQualityReflection),
    Session(AggregatedSession),
    Feature(AggregatedFeature),
}

impl ActivityItem {
    /// The timestamp used for feed ordering (seconds since epoch).
    pub fn activity_timestamp(&self) -> i64 {
        match self {
            ActivityItem::Commit(c) => c.created_at,
            ActivityItem::Handoff(h) => h.created_at,
            ActivityItem::FeatureError(e) => e.created_at,
            ActivityItem::QualityReflection(q) => q.created_at,
            // Session: started_at is guaranteed non-null for feed items
            ActivityItem::Session(s) => s.started_at.unwrap_or(0),
            // Feature: updated_at is guaranteed non-null for feed items
            ActivityItem::Feature(f) => f.updated_at.unwrap_or(0),
        }
    }

    /// The stable `_id` (meta_id composite key) of the underlying entity.
    pub fn activity_meta_id(&self) -> &str {
        match self {
            ActivityItem::Commit(c) => &c.meta_id,
            ActivityItem::Handoff(h) => &h.meta_id,
            ActivityItem::FeatureError(e) => &e.meta_id,
            ActivityItem::QualityReflection(q) => &q.meta_id,
            ActivityItem::Session(s) => &s.meta_id,
            ActivityItem::Feature(f) => &f.meta_id,
        }
    }
}

/// Filters for the activity feed query.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActivityFeedFilters {
    pub source_alias: Option<String>,
    pub project_id: Option<String>,
    /// Restrict to specific entity kinds (commit, handoff, feature_error,
    /// quality_reflection, session, feature).  `None` means all kinds.
    pub entity_kinds: Option<Vec<String>>,
    /// Maximum number of items to return (default 20, max 1000).
    pub limit: Option<i64>,
    /// Opaque cursor returned by a previous page to fetch the next page.
    pub cursor: Option<String>,
}

/// A page of activity feed items with pagination metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityFeedPage {
    pub items: Vec<ActivityItem>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

// ---- Cursor helpers ----

/// Encode an activity cursor as "timestamp:meta_id".
/// The cursor is an opaque string — callers must not parse it directly.
pub fn encode_activity_cursor(timestamp: i64, meta_id: &str) -> String {
    format!("{timestamp}:{meta_id}")
}

/// Decode an activity cursor produced by [`encode_activity_cursor`].
/// Returns `None` if the string is malformed.
pub fn decode_activity_cursor(cursor: &str) -> Option<(i64, String)> {
    let (ts_str, meta_id) = cursor.split_once(':')?;
    let ts: i64 = ts_str.parse().ok()?;
    Some((ts, meta_id.to_string()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchFilters {
    pub query: String,
    pub source_alias: Option<String>,
    pub entity_kinds: Option<Vec<String>>,
    pub per_entity_limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSearchResult {
    #[serde(rename = "_entityKind")]
    pub entity_kind: String,
    #[serde(rename = "_rank")]
    pub rank: f64,
    #[serde(rename = "_searchMethod")]
    pub search_method: String,
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "_sourceDb")]
    pub source_db: String,
    #[serde(rename = "_sourceAlias")]
    pub source_alias: String,
    pub entity: serde_json::Value,
}

// ===================
// CONFIG
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncConfig {
    pub default_interval: i64,
    pub live_interval: i64,
    #[serde(rename = "cacheTTL")]
    pub cache_ttl: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub scan_paths: Vec<String>,
    pub scan_depth: i64,
    pub exclude_patterns: Vec<String>,
    pub sync: SyncConfig,
    pub theme: Theme,
}

// ============================================================
// COMPOSITE ID UTILITIES
// ============================================================

/// Parse a composite ID of the form "alias:uuid" into (alias, id).
/// Returns None if the input does not contain a colon.
pub fn parse_composite_id(composite_id: &str) -> Option<(&str, &str)> {
    composite_id.split_once(':')
}

/// Create a composite ID from an alias and a raw entity ID.
pub fn make_composite_id(alias: &str, id: &str) -> String {
    format!("{alias}:{id}")
}

// ============================================================
// EFFECTIVE STATUS LOGIC
// ============================================================

/// Sessions inactive for more than 2 days are treated as completed.
pub const SESSION_COMPLETE_AFTER_SECS: i64 = 2 * 24 * 3600;

/// Projects inactive for more than 7 days are treated as completed.
pub const PROJECT_COMPLETE_AFTER_SECS: i64 = 7 * 24 * 3600;

/// Last activity timestamp for a session (for staleness checks).
/// Uses completed_at if set, else started_at.
fn session_last_activity(session: &Session) -> Option<i64> {
    session.completed_at.or(session.started_at)
}

/// Effective session status for display: treat stale sessions as completed.
/// A session is effectively "completed" if its status is already Completed,
/// or if its last activity was more than 2 days ago.
pub fn get_effective_session_status(session: &Session, now_sec: i64) -> SessionStatus {
    if session.status == SessionStatus::Completed {
        return SessionStatus::Completed;
    }
    if let Some(last) = session_last_activity(session)
        && now_sec - last >= SESSION_COMPLETE_AFTER_SECS
    {
        return SessionStatus::Completed;
    }
    session.status.clone()
}

/// Latest activity timestamp for a project from its sessions and features.
fn project_last_activity(sessions: &[Session], features: &[Feature]) -> i64 {
    let mut latest: i64 = 0;
    for s in sessions {
        let t = session_last_activity(s).unwrap_or(0);
        if t > latest {
            latest = t;
        }
    }
    for f in features {
        let t = f.updated_at.unwrap_or(0);
        if t > latest {
            latest = t;
        }
    }
    latest
}

/// True if the project's last activity (sessions + features) is older than 7 days.
pub fn is_project_effectively_complete(
    sessions: &[Session],
    features: &[Feature],
    now_sec: i64,
) -> bool {
    let last = project_last_activity(sessions, features);
    last > 0 && now_sec - last >= PROJECT_COMPLETE_AFTER_SECS
}

// ===================
// TESTS
// ===================

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    // ---- Enum serialization roundtrips ----

    #[test]
    fn session_status_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&SessionStatus::Pending).unwrap(), "\"pending\"");
        assert_eq!(serde_json::to_string(&SessionStatus::Active).unwrap(), "\"active\"");
        assert_eq!(serde_json::to_string(&SessionStatus::Completed).unwrap(), "\"completed\"");
    }

    #[test]
    fn session_status_deserializes_snake_case() {
        let v: SessionStatus = serde_json::from_str("\"pending\"").unwrap();
        assert!(matches!(v, SessionStatus::Pending));
        let v: SessionStatus = serde_json::from_str("\"active\"").unwrap();
        assert!(matches!(v, SessionStatus::Active));
        let v: SessionStatus = serde_json::from_str("\"completed\"").unwrap();
        assert!(matches!(v, SessionStatus::Completed));
    }

    #[test]
    fn feature_status_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&FeatureStatus::Pending).unwrap(), "\"pending\"");
        assert_eq!(serde_json::to_string(&FeatureStatus::InProgress).unwrap(), "\"in_progress\"");
        assert_eq!(serde_json::to_string(&FeatureStatus::Passed).unwrap(), "\"passed\"");
        assert_eq!(serde_json::to_string(&FeatureStatus::Failed).unwrap(), "\"failed\"");
        assert_eq!(serde_json::to_string(&FeatureStatus::Blocked).unwrap(), "\"blocked\"");
        assert_eq!(serde_json::to_string(&FeatureStatus::Archived).unwrap(), "\"archived\"");
    }

    #[test]
    fn feature_status_roundtrip() {
        let original = FeatureStatus::InProgress;
        let json = serde_json::to_string(&original).unwrap();
        let restored: FeatureStatus = serde_json::from_str(&json).unwrap();
        assert!(matches!(restored, FeatureStatus::InProgress));
    }

    #[test]
    fn memory_relation_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&MemoryRelation::Updates).unwrap(), "\"updates\"");
        assert_eq!(serde_json::to_string(&MemoryRelation::Contradicts).unwrap(), "\"contradicts\"");
        assert_eq!(serde_json::to_string(&MemoryRelation::RelatedTo).unwrap(), "\"related_to\"");
        assert_eq!(serde_json::to_string(&MemoryRelation::PartOf).unwrap(), "\"part_of\"");
    }

    #[test]
    fn error_type_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&ErrorType::TestFailure).unwrap(), "\"test_failure\"");
        assert_eq!(serde_json::to_string(&ErrorType::BuildError).unwrap(), "\"build_error\"");
        assert_eq!(serde_json::to_string(&ErrorType::RuntimeError).unwrap(), "\"runtime_error\"");
        assert_eq!(serde_json::to_string(&ErrorType::Blocked).unwrap(), "\"blocked\"");
        assert_eq!(serde_json::to_string(&ErrorType::Other).unwrap(), "\"other\"");
    }

    #[test]
    fn reflection_type_serializes_snake_case() {
        assert_eq!(
            serde_json::to_string(&ReflectionType::FeatureComplete).unwrap(),
            "\"feature_complete\""
        );
        assert_eq!(
            serde_json::to_string(&ReflectionType::SessionComplete).unwrap(),
            "\"session_complete\""
        );
        assert_eq!(serde_json::to_string(&ReflectionType::Handoff).unwrap(), "\"handoff\"");
    }

    #[test]
    fn theme_serializes_snake_case() {
        assert_eq!(serde_json::to_string(&Theme::Light).unwrap(), "\"light\"");
        assert_eq!(serde_json::to_string(&Theme::Dark).unwrap(), "\"dark\"");
        assert_eq!(serde_json::to_string(&Theme::System).unwrap(), "\"system\"");
    }

    #[test]
    fn theme_roundtrip() {
        let json = serde_json::to_string(&Theme::System).unwrap();
        let restored: Theme = serde_json::from_str(&json).unwrap();
        assert!(matches!(restored, Theme::System));
    }

    // ---- SyncConfig cacheTTL key ----

    #[test]
    fn sync_config_cache_ttl_key_is_correct() {
        let cfg = SyncConfig {
            default_interval: 30,
            live_interval: 5,
            cache_ttl: 300,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        // Must contain "cacheTTL" (not "cacheTtl")
        assert!(
            json.contains("\"cacheTTL\""),
            "Expected \"cacheTTL\" in JSON, got: {json}"
        );
        assert!(
            !json.contains("\"cacheTtl\""),
            "Unexpected \"cacheTtl\" found in JSON: {json}"
        );
        // Roundtrip
        let restored: SyncConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.cache_ttl, 300);
        assert_eq!(restored.default_interval, 30);
        assert_eq!(restored.live_interval, 5);
    }

    // ---- AggregatedProject key names ----

    #[test]
    fn aggregated_project_meta_keys_present() {
        let p = AggregatedProject {
            id: "id1".into(),
            name: "My Project".into(),
            project_type: "rust".into(),
            workspace_path: None,
            depends_on: None,
            ready_threshold: 2,
            created_at: 1_000_000,
            meta_id: "meta-001".into(),
            source_db: "/path/to/db".into(),
            source_alias: "work".into(),
            display_name: "My Project (work)".into(),
        };
        let json = serde_json::to_string(&p).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert!(v.get("_id").is_some(), "_id key missing");
        assert!(v.get("_sourceDb").is_some(), "_sourceDb key missing");
        assert!(v.get("_sourceAlias").is_some(), "_sourceAlias key missing");
        assert!(v.get("_displayName").is_some(), "_displayName key missing");

        assert_eq!(v["_id"], "meta-001");
        assert_eq!(v["_sourceDb"], "/path/to/db");
        assert_eq!(v["_sourceAlias"], "work");
        assert_eq!(v["_displayName"], "My Project (work)");
    }

    #[test]
    fn aggregated_project_roundtrip() {
        let p = AggregatedProject {
            id: "proj-1".into(),
            name: "Test".into(),
            project_type: "node".into(),
            workspace_path: Some("/home/user/proj".into()),
            depends_on: None,
            ready_threshold: 1,
            created_at: 9999,
            meta_id: "m1".into(),
            source_db: "db.sqlite".into(),
            source_alias: "local".into(),
            display_name: "Test (local)".into(),
        };
        let json = serde_json::to_string(&p).unwrap();
        let restored: AggregatedProject = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, p.id);
        assert_eq!(restored.meta_id, "m1");
        assert_eq!(restored.source_alias, "local");
        assert_eq!(restored.display_name, "Test (local)");
        assert_eq!(restored.workspace_path, Some("/home/user/proj".into()));
    }

    // ---- AggregatedSession._displayStatus optional field ----

    #[test]
    fn aggregated_session_display_status_absent_when_none() {
        let s = AggregatedSession {
            id: "s1".into(),
            project_id: "p1".into(),
            session_number: 1,
            status: SessionStatus::Active,
            is_initializer: 0,
            started_at: None,
            completed_at: None,
            progress_notes: None,
            meta_id: "m2".into(),
            source_db: "db.sqlite".into(),
            source_alias: "local".into(),
            agg_project_id: "agg-p1".into(),
            display_status: None,
        };
        let json = serde_json::to_string(&s).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        // _displayStatus should not appear when None
        assert!(
            v.get("_displayStatus").is_none(),
            "_displayStatus should be absent when None, got: {json}"
        );
    }

    #[test]
    fn aggregated_session_display_status_present_when_some() {
        let s = AggregatedSession {
            id: "s1".into(),
            project_id: "p1".into(),
            session_number: 2,
            status: SessionStatus::Completed,
            is_initializer: 0,
            started_at: Some(100),
            completed_at: Some(200),
            progress_notes: None,
            meta_id: "m3".into(),
            source_db: "db.sqlite".into(),
            source_alias: "local".into(),
            agg_project_id: "agg-p1".into(),
            display_status: Some(SessionStatus::Completed),
        };
        let json = serde_json::to_string(&s).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_displayStatus"], "completed");
    }

    // ---- CacheEntry<DashboardStats> generic roundtrip ----

    #[test]
    fn cache_entry_dashboard_stats_roundtrip() {
        let mut features_by_status = HashMap::new();
        features_by_status.insert("pending".to_string(), 5_i64);
        features_by_status.insert("in_progress".to_string(), 2_i64);

        let mut memories_by_type = HashMap::new();
        memories_by_type.insert("pattern".to_string(), 10_i64);

        let stats = DashboardStats {
            total_projects: 3,
            total_features: 7,
            features_by_status,
            total_sessions: 4,
            active_sessions: 1,
            total_memories: 10,
            memories_by_type,
            total_associations: 6,
            avg_importance: 0.75,
            unresolved_issues: 2,
            database_count: 1,
        };

        let entry = CacheEntry {
            data: stats,
            timestamp: 1_700_000_000,
            ttl: 300,
            invalidated_by: vec!["projects".to_string(), "sessions".to_string()],
        };

        let json = serde_json::to_string(&entry).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        // CacheEntry fields use camelCase
        assert!(v.get("timestamp").is_some());
        assert!(v.get("invalidatedBy").is_some());
        assert_eq!(v["ttl"], 300);

        // Roundtrip
        let restored: CacheEntry<DashboardStats> = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.timestamp, 1_700_000_000);
        assert_eq!(restored.data.total_projects, 3);
        assert_eq!(restored.data.total_features, 7);
        assert_eq!(restored.data.active_sessions, 1);
        assert_eq!(restored.invalidated_by, vec!["projects", "sessions"]);
    }

    // ---- DashboardStats.featuresByStatus HashMap serialization ----

    #[test]
    fn dashboard_stats_features_by_status_hashmap() {
        let mut features_by_status = HashMap::new();
        features_by_status.insert("passed".to_string(), 10_i64);
        features_by_status.insert("failed".to_string(), 3_i64);
        features_by_status.insert("blocked".to_string(), 1_i64);

        let stats = DashboardStats {
            total_projects: 1,
            total_features: 14,
            features_by_status,
            total_sessions: 2,
            active_sessions: 0,
            total_memories: 5,
            memories_by_type: HashMap::new(),
            total_associations: 0,
            avg_importance: 0.5,
            unresolved_issues: 0,
            database_count: 1,
        };

        let json = serde_json::to_string(&stats).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();

        // DashboardStats uses camelCase
        let fbs = v.get("featuresByStatus").expect("featuresByStatus key missing");
        assert_eq!(fbs["passed"], 10);
        assert_eq!(fbs["failed"], 3);
        assert_eq!(fbs["blocked"], 1);

        // Roundtrip
        let restored: DashboardStats = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.features_by_status["passed"], 10);
        assert_eq!(restored.total_projects, 1);
    }

    // ---- MemoryFilters.tags as Vec<String> deserialization ----

    #[test]
    fn memory_filters_tags_vec_deserialization() {
        let json = r#"{"tags": ["rust", "architecture", "pattern"]}"#;
        let f: MemoryFilters = serde_json::from_str(json).unwrap();
        assert_eq!(
            f.tags,
            Some(vec!["rust".to_string(), "architecture".to_string(), "pattern".to_string()])
        );
        assert!(f.source_alias.is_none());
        assert!(f.project_id.is_none());
        assert!(f.memory_type.is_none());
    }

    #[test]
    fn memory_filters_tags_absent_is_none() {
        let json = r#"{"minImportance": 0.5}"#;
        let f: MemoryFilters = serde_json::from_str(json).unwrap();
        assert!(f.tags.is_none());
        assert_eq!(f.min_importance, Some(0.5));
    }

    #[test]
    fn memory_filters_tags_serialization_roundtrip() {
        let filters = MemoryFilters {
            source_alias: Some("local".into()),
            project_id: None,
            tags: Some(vec!["rust".into(), "pattern".into()]),
            memory_type: Some("decision".into()),
            min_importance: Some(0.7),
            limit: Some(20),
        };
        let json = serde_json::to_string(&filters).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        // Verify camelCase keys
        assert!(v.get("sourceAlias").is_some());
        assert!(v.get("minImportance").is_some());
        assert!(v.get("memoryType").is_some());
        let tags = v["tags"].as_array().unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0], "rust");
        assert_eq!(tags[1], "pattern");
    }

    // ---- Base entity struct roundtrips ----

    #[test]
    fn project_serialize_deserialize_roundtrip() {
        let p = Project {
            id: "proj-abc".into(),
            name: "Conductor Desktop".into(),
            project_type: "rust".into(),
            workspace_path: Some("/Users/dev/conductor".into()),
            depends_on: None,
            ready_threshold: 2,
            created_at: 1_700_000_000,
        };
        let json = serde_json::to_string(&p).unwrap();
        let restored: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "proj-abc");
        assert_eq!(restored.name, "Conductor Desktop");
        assert_eq!(restored.project_type, "rust");
        assert_eq!(restored.workspace_path, Some("/Users/dev/conductor".into()));
        assert!(restored.depends_on.is_none());
        assert_eq!(restored.ready_threshold, 2);
        assert_eq!(restored.created_at, 1_700_000_000);
    }

    #[test]
    fn session_serialize_deserialize_roundtrip() {
        let s = Session {
            id: "sess-1".into(),
            project_id: "proj-abc".into(),
            session_number: 3,
            status: SessionStatus::Active,
            is_initializer: 0,
            started_at: Some(1_700_000_100),
            completed_at: None,
            progress_notes: Some("Working on tests".into()),
        };
        let json = serde_json::to_string(&s).unwrap();
        let restored: Session = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "sess-1");
        assert_eq!(restored.session_number, 3);
        assert!(matches!(restored.status, SessionStatus::Active));
        assert_eq!(restored.started_at, Some(1_700_000_100));
        assert!(restored.completed_at.is_none());
    }

    #[test]
    fn feature_serialize_deserialize_roundtrip() {
        let f = Feature {
            id: "feat-1".into(),
            project_id: "proj-abc".into(),
            category: "rust-backend".into(),
            phase: 2,
            description: "Port entity types".into(),
            steps: None,
            depends_on: None,
            status: FeatureStatus::InProgress,
            priority: 1,
            attempt_count: 0,
            last_error: None,
            updated_at: Some(1_700_000_200),
            session_id: Some("sess-1".into()),
            commit_hash: None,
            archive_reason: None,
        };
        let json = serde_json::to_string(&f).unwrap();
        let restored: Feature = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "feat-1");
        assert_eq!(restored.category, "rust-backend");
        assert!(matches!(restored.status, FeatureStatus::InProgress));
        assert_eq!(restored.phase, 2);
        assert_eq!(restored.session_id, Some("sess-1".into()));
    }

    #[test]
    fn memory_serialize_deserialize_roundtrip() {
        let m = Memory {
            id: "mem-1".into(),
            project_id: Some("proj-abc".into()),
            name: "rust-serde-patterns".into(),
            content: "Use serde rename_all for camelCase".into(),
            tags: Some("[\"rust\",\"serde\"]".into()),
            memory_type: "pattern".into(),
            importance: 0.9,
            access_count: 5,
            created_at: 1_700_000_300,
            last_accessed_at: Some(1_700_000_400),
        };
        let json = serde_json::to_string(&m).unwrap();
        let restored: Memory = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "mem-1");
        assert_eq!(restored.importance, 0.9);
        assert_eq!(restored.memory_type, "pattern");
        assert_eq!(restored.access_count, 5);
    }

    #[test]
    fn memory_association_serialize_deserialize_roundtrip() {
        let ma = MemoryAssociation {
            id: "assoc-1".into(),
            source_id: "mem-1".into(),
            target_id: "mem-2".into(),
            relation: MemoryRelation::RelatedTo,
            created_at: 1_700_000_500,
        };
        let json = serde_json::to_string(&ma).unwrap();
        let restored: MemoryAssociation = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "assoc-1");
        assert!(matches!(restored.relation, MemoryRelation::RelatedTo));

        // Confirm snake_case
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["relation"], "related_to");
    }

    #[test]
    fn handoff_serialize_deserialize_roundtrip() {
        let h = Handoff {
            id: "hoff-1".into(),
            project_id: "proj-abc".into(),
            session_id: "sess-1".into(),
            current_task: Some("Writing tests".into()),
            next_steps: Some("[\"run tests\"]".into()),
            blockers: None,
            files_modified: None,
            git_commit: Some("abc123".into()),
            created_at: 1_700_000_600,
        };
        let json = serde_json::to_string(&h).unwrap();
        let restored: Handoff = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "hoff-1");
        assert_eq!(restored.git_commit, Some("abc123".into()));
        assert!(restored.blockers.is_none());
    }

    #[test]
    fn commit_serialize_deserialize_roundtrip() {
        let c = Commit {
            id: "commit-1".into(),
            feature_id: "feat-1".into(),
            session_id: "sess-1".into(),
            commit_hash: "deadbeef".into(),
            message: Some("Add entity types".into()),
            files_changed: Some("[\"lib.rs\"]".into()),
            created_at: 1_700_000_700,
        };
        let json = serde_json::to_string(&c).unwrap();
        let restored: Commit = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.commit_hash, "deadbeef");
        assert_eq!(restored.message, Some("Add entity types".into()));
    }

    #[test]
    fn feature_error_serialize_deserialize_roundtrip() {
        let fe = FeatureError {
            id: "err-1".into(),
            feature_id: "feat-1".into(),
            session_id: "sess-1".into(),
            error: "compilation failed".into(),
            error_type: ErrorType::BuildError,
            stack_trace: None,
            attempt_number: 2,
            created_at: 1_700_000_800,
        };
        let json = serde_json::to_string(&fe).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["error_type"], "build_error");

        let restored: FeatureError = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "err-1");
        assert!(matches!(restored.error_type, ErrorType::BuildError));
        assert_eq!(restored.attempt_number, 2);
    }

    #[test]
    fn quality_reflection_serialize_deserialize_roundtrip() {
        let qr = QualityReflection {
            id: "qr-1".into(),
            project_id: "proj-abc".into(),
            feature_id: Some("feat-1".into()),
            session_id: None,
            handoff_id: None,
            reflection_type: ReflectionType::FeatureComplete,
            shortcuts_taken: None,
            tests_skipped: None,
            tests_removed: None,
            known_limitations: None,
            deferred_work: None,
            technical_debt: None,
            resolved: 0,
            resolved_at: None,
            resolved_notes: None,
            created_at: 1_700_000_900,
        };
        let json = serde_json::to_string(&qr).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["reflection_type"], "feature_complete");

        let restored: QualityReflection = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.id, "qr-1");
        assert!(matches!(restored.reflection_type, ReflectionType::FeatureComplete));
        assert_eq!(restored.feature_id, Some("feat-1".into()));
        assert!(restored.session_id.is_none());
    }

    // ---- Filter types ----

    #[test]
    fn feature_filters_camel_case_keys() {
        let ff = FeatureFilters {
            source_alias: Some("work".into()),
            project_id: Some("proj-1".into()),
            status: Some(FeatureStatus::Passed),
            include_archived: Some(false),
            phase: Some(3),
            category: Some("rust-backend".into()),
            search: Some("query".into()),
            limit: Some(50),
            offset: Some(0),
        };
        let json = serde_json::to_string(&ff).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("sourceAlias").is_some(), "sourceAlias key missing");
        assert!(v.get("projectId").is_some(), "projectId key missing");
        assert!(v.get("includeArchived").is_some(), "includeArchived key missing");
        assert_eq!(v["sourceAlias"], "work");
        assert_eq!(v["status"], "passed");
    }

    #[test]
    fn feature_filters_default_is_all_none() {
        let ff = FeatureFilters::default();
        let json = serde_json::to_string(&ff).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        // All optional fields should serialize as null when default
        assert!(v["sourceAlias"].is_null());
        assert!(v["projectId"].is_null());
        assert!(v["status"].is_null());
    }

    #[test]
    fn session_filters_roundtrip() {
        let sf = SessionFilters {
            source_alias: None,
            project_id: Some("proj-1".into()),
            status: Some(SessionStatus::Pending),
            limit: Some(10),
        };
        let json = serde_json::to_string(&sf).unwrap();
        let restored: SessionFilters = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.project_id, Some("proj-1".into()));
        assert!(matches!(restored.status, Some(SessionStatus::Pending)));
        assert_eq!(restored.limit, Some(10));
    }

    #[test]
    fn project_filters_roundtrip() {
        let pf = ProjectFilters {
            source_alias: Some("local".into()),
            project_type: Some("rust".into()),
            search: Some("conductor".into()),
        };
        let json = serde_json::to_string(&pf).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("sourceAlias").is_some());
        assert!(v.get("projectType").is_some());
        let restored: ProjectFilters = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.search, Some("conductor".into()));
    }

    #[test]
    fn memory_association_filters_roundtrip() {
        let maf = MemoryAssociationFilters {
            source_alias: None,
            memory_id: Some("mem-1".into()),
            relation: Some(MemoryRelation::PartOf),
            limit: Some(5),
        };
        let json = serde_json::to_string(&maf).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["relation"], "part_of");
        let restored: MemoryAssociationFilters = serde_json::from_str(&json).unwrap();
        assert!(matches!(restored.relation, Some(MemoryRelation::PartOf)));
        assert_eq!(restored.limit, Some(5));
    }

    #[test]
    fn quality_filters_roundtrip() {
        let qf = QualityFilters {
            source_alias: None,
            project_id: Some("proj-1".into()),
            include_resolved: Some(true),
            reflection_type: Some(ReflectionType::Handoff),
            limit: None,
        };
        let json = serde_json::to_string(&qf).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("includeResolved").is_some());
        assert!(v.get("reflectionType").is_some());
        assert_eq!(v["reflectionType"], "handoff");
    }

    #[test]
    fn handoff_filters_roundtrip() {
        let hf = HandoffFilters {
            source_alias: Some("dev".into()),
            project_id: Some("proj-1".into()),
            session_id: Some("sess-1".into()),
            limit: Some(3),
        };
        let json = serde_json::to_string(&hf).unwrap();
        let restored: HandoffFilters = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.source_alias, Some("dev".into()));
        assert_eq!(restored.session_id, Some("sess-1".into()));
    }

    #[test]
    fn commit_filters_roundtrip() {
        let cf = CommitFilters {
            source_alias: None,
            project_id: None,
            session_id: Some("sess-1".into()),
            feature_id: Some("feat-1".into()),
            limit: Some(100),
        };
        let json = serde_json::to_string(&cf).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("sessionId").is_some());
        assert!(v.get("featureId").is_some());
        let restored: CommitFilters = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.feature_id, Some("feat-1".into()));
    }

    #[test]
    fn feature_error_filters_roundtrip() {
        let fef = FeatureErrorFilters {
            source_alias: None,
            project_id: None,
            session_id: None,
            feature_id: Some("feat-1".into()),
            error_type: Some(ErrorType::RuntimeError),
            limit: Some(10),
        };
        let json = serde_json::to_string(&fef).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["errorType"], "runtime_error");
        let restored: FeatureErrorFilters = serde_json::from_str(&json).unwrap();
        assert!(matches!(restored.error_type, Some(ErrorType::RuntimeError)));
    }

    // ---- DatabaseConnection and SyncState ----

    #[test]
    fn database_connection_camel_case_keys() {
        let dc = DatabaseConnection {
            path: "/tmp/test.db".into(),
            alias: "test".into(),
            mtime: 1_700_000_000,
            project_count: 3,
            is_valid: true,
        };
        let json = serde_json::to_string(&dc).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("projectCount").is_some(), "projectCount key missing");
        assert!(v.get("isValid").is_some(), "isValid key missing");
        assert_eq!(v["isValid"], true);
        assert_eq!(v["projectCount"], 3);
    }

    #[test]
    fn sync_state_camel_case_keys() {
        let ss = SyncState {
            databases: vec![],
            last_sync: 1_700_000_000,
            is_live_mode: false,
            poll_interval: 30,
        };
        let json = serde_json::to_string(&ss).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("lastSync").is_some());
        assert!(v.get("isLiveMode").is_some());
        assert!(v.get("pollInterval").is_some());
        let restored: SyncState = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.last_sync, 1_700_000_000);
        assert!(!restored.is_live_mode);
    }

    // ---- Config full roundtrip ----

    #[test]
    fn config_full_roundtrip() {
        let cfg = Config {
            scan_paths: vec!["/home/user".into(), "/workspace".into()],
            scan_depth: 3,
            exclude_patterns: vec!["node_modules".into(), ".git".into()],
            sync: SyncConfig {
                default_interval: 60,
                live_interval: 5,
                cache_ttl: 600,
            },
            theme: Theme::Dark,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("scanPaths").is_some());
        assert!(v.get("scanDepth").is_some());
        assert!(v.get("excludePatterns").is_some());
        assert!(v["sync"]["cacheTTL"].as_i64().is_some());
        assert_eq!(v["theme"], "dark");

        let restored: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.scan_depth, 3);
        assert_eq!(restored.sync.cache_ttl, 600);
        assert!(matches!(restored.theme, Theme::Dark));
        assert_eq!(restored.scan_paths.len(), 2);
    }

    // ---- AggregatedQualityReflection optional computed fields ----

    #[test]
    fn aggregated_quality_reflection_optional_ids_absent_when_none() {
        let aqr = AggregatedQualityReflection {
            id: "aqr-1".into(),
            project_id: "proj-abc".into(),
            feature_id: None,
            session_id: None,
            handoff_id: None,
            reflection_type: ReflectionType::SessionComplete,
            shortcuts_taken: None,
            tests_skipped: None,
            tests_removed: None,
            known_limitations: None,
            deferred_work: None,
            technical_debt: None,
            resolved: 0,
            resolved_at: None,
            resolved_notes: None,
            created_at: 1_700_001_000,
            meta_id: "m4".into(),
            source_db: "db.sqlite".into(),
            source_alias: "local".into(),
            agg_project_id: "agg-proj-abc".into(),
            agg_feature_id: None,
            agg_session_id: None,
        };
        let json = serde_json::to_string(&aqr).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        // _featureId and _sessionId should be absent (skip_serializing_if = None)
        assert!(
            v.get("_featureId").is_none(),
            "_featureId should be absent when None"
        );
        assert!(
            v.get("_sessionId").is_none(),
            "_sessionId should be absent when None"
        );
        assert!(v.get("_projectId").is_some());
        assert_eq!(v["_projectId"], "agg-proj-abc");
    }

    // ---- AggregatedMemory parsed_tags and effective_importance ----

    #[test]
    fn aggregated_memory_computed_fields_roundtrip() {
        let am = AggregatedMemory {
            id: "mem-1".into(),
            project_id: Some("proj-1".into()),
            name: "test-memory".into(),
            content: "some content".into(),
            tags: Some("[\"rust\"]".into()),
            memory_type: "pattern".into(),
            importance: 0.8,
            access_count: 3,
            created_at: 1_700_001_100,
            last_accessed_at: None,
            meta_id: "m5".into(),
            source_db: "db.sqlite".into(),
            source_alias: "local".into(),
            agg_project_id: Some("agg-proj-1".into()),
            parsed_tags: vec!["rust".into()],
            effective_importance: 0.85,
            is_legacy: false,
        };
        let json = serde_json::to_string(&am).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("_parsedTags").is_some(), "_parsedTags key missing");
        assert!(v.get("_effectiveImportance").is_some(), "_effectiveImportance key missing");
        assert!(v.get("_isLegacy").is_some(), "_isLegacy key missing");
        assert_eq!(v["_isLegacy"], false);

        let tags = v["_parsedTags"].as_array().unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0], "rust");

        let restored: AggregatedMemory = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.effective_importance, 0.85);
        assert_eq!(restored.parsed_tags, vec!["rust".to_string()]);
        assert!(!restored.is_legacy);
    }

    #[test]
    fn parse_composite_id_normal() {
        assert_eq!(parse_composite_id("alias:uuid-1234"), Some(("alias", "uuid-1234")));
    }

    #[test]
    fn parse_composite_id_multiple_colons() {
        assert_eq!(parse_composite_id("alias:part1:part2"), Some(("alias", "part1:part2")));
    }

    #[test]
    fn parse_composite_id_no_colon() {
        assert_eq!(parse_composite_id("nocolon"), None);
    }

    #[test]
    fn parse_composite_id_empty() {
        assert_eq!(parse_composite_id(""), None);
    }

    #[test]
    fn make_composite_id_basic() {
        assert_eq!(make_composite_id("myalias", "uuid-1234"), "myalias:uuid-1234");
    }

    #[test]
    fn composite_id_roundtrip() {
        let alias = "test-db";
        let id = "abc-123-def";
        let composite = make_composite_id(alias, id);
        assert_eq!(parse_composite_id(&composite), Some((alias, id)));
    }

    // Helper to create a minimal Session for testing
    fn make_test_session(status: SessionStatus, started_at: Option<i64>, completed_at: Option<i64>) -> Session {
        Session {
            id: "s1".to_string(),
            project_id: "p1".to_string(),
            session_number: 1,
            status,
            is_initializer: 0,
            started_at,
            completed_at,
            progress_notes: None,
        }
    }

    fn make_test_feature(updated_at: Option<i64>) -> Feature {
        Feature {
            id: "f1".to_string(),
            project_id: "p1".to_string(),
            category: "test".to_string(),
            phase: 1,
            description: "test".to_string(),
            steps: None,
            depends_on: None,
            status: FeatureStatus::Pending,
            priority: 0,
            attempt_count: 0,
            last_error: None,
            updated_at,
            session_id: None,
            commit_hash: None,
            archive_reason: None,
        }
    }

    #[test]
    fn effective_status_already_completed() {
        let s = make_test_session(SessionStatus::Completed, Some(1000), Some(2000));
        assert_eq!(get_effective_session_status(&s, 999_999_999), SessionStatus::Completed);
    }

    #[test]
    fn effective_status_active_recent() {
        let now = 1_000_000;
        let s = make_test_session(SessionStatus::Active, Some(now - 1000), None);
        assert_eq!(get_effective_session_status(&s, now), SessionStatus::Active);
    }

    #[test]
    fn effective_status_active_stale() {
        let now = 1_000_000;
        let started = now - SESSION_COMPLETE_AFTER_SECS - 1;
        let s = make_test_session(SessionStatus::Active, Some(started), None);
        assert_eq!(get_effective_session_status(&s, now), SessionStatus::Completed);
    }

    #[test]
    fn effective_status_pending_no_timestamps() {
        let s = make_test_session(SessionStatus::Pending, None, None);
        assert_eq!(get_effective_session_status(&s, 1_000_000), SessionStatus::Pending);
    }

    #[test]
    fn project_not_complete_recent_activity() {
        let now = 1_000_000;
        let sessions = vec![make_test_session(SessionStatus::Active, Some(now - 1000), None)];
        let features = vec![make_test_feature(Some(now - 500))];
        assert!(!is_project_effectively_complete(&sessions, &features, now));
    }

    #[test]
    fn project_complete_stale_activity() {
        let now = 1_000_000;
        let old = now - PROJECT_COMPLETE_AFTER_SECS - 1;
        let sessions = vec![make_test_session(SessionStatus::Completed, Some(old), Some(old))];
        let features = vec![make_test_feature(Some(old))];
        assert!(is_project_effectively_complete(&sessions, &features, now));
    }

    #[test]
    fn project_not_complete_no_data() {
        let now = 1_000_000;
        assert!(!is_project_effectively_complete(&[], &[], now));
    }

    // ---- ActivityItem ----

    fn make_aggregated_commit(ts: i64, meta_id: &str) -> AggregatedCommit {
        AggregatedCommit {
            id: meta_id.to_string(),
            feature_id: "f1".to_string(),
            session_id: "s1".to_string(),
            commit_hash: "abc".to_string(),
            message: None,
            files_changed: None,
            created_at: ts,
            meta_id: meta_id.to_string(),
            source_db: "db.sqlite".to_string(),
            source_alias: "local".to_string(),
            agg_feature_id: "local:f1".to_string(),
            agg_session_id: "local:s1".to_string(),
        }
    }

    fn make_aggregated_handoff(ts: i64, meta_id: &str) -> AggregatedHandoff {
        AggregatedHandoff {
            id: meta_id.to_string(),
            project_id: "p1".to_string(),
            session_id: "s1".to_string(),
            current_task: None,
            next_steps: None,
            blockers: None,
            files_modified: None,
            git_commit: None,
            created_at: ts,
            meta_id: meta_id.to_string(),
            source_db: "db.sqlite".to_string(),
            source_alias: "local".to_string(),
            agg_project_id: "local:p1".to_string(),
            agg_session_id: "local:s1".to_string(),
        }
    }

    fn make_aggregated_feature_error(ts: i64, meta_id: &str) -> AggregatedFeatureError {
        AggregatedFeatureError {
            id: meta_id.to_string(),
            feature_id: "f1".to_string(),
            session_id: "s1".to_string(),
            error: "err".to_string(),
            error_type: ErrorType::Other,
            stack_trace: None,
            attempt_number: 1,
            created_at: ts,
            meta_id: meta_id.to_string(),
            source_db: "db.sqlite".to_string(),
            source_alias: "local".to_string(),
            agg_feature_id: "local:f1".to_string(),
            agg_session_id: "local:s1".to_string(),
        }
    }

    fn make_aggregated_quality_reflection(ts: i64, meta_id: &str) -> AggregatedQualityReflection {
        AggregatedQualityReflection {
            id: meta_id.to_string(),
            project_id: "p1".to_string(),
            feature_id: None,
            session_id: None,
            handoff_id: None,
            reflection_type: ReflectionType::FeatureComplete,
            shortcuts_taken: None,
            tests_skipped: None,
            tests_removed: None,
            known_limitations: None,
            deferred_work: None,
            technical_debt: None,
            resolved: 0,
            resolved_at: None,
            resolved_notes: None,
            created_at: ts,
            meta_id: meta_id.to_string(),
            source_db: "db.sqlite".to_string(),
            source_alias: "local".to_string(),
            agg_project_id: "local:p1".to_string(),
            agg_feature_id: None,
            agg_session_id: None,
        }
    }

    fn make_aggregated_session(started_at: Option<i64>, meta_id: &str) -> AggregatedSession {
        AggregatedSession {
            id: meta_id.to_string(),
            project_id: "p1".to_string(),
            session_number: 1,
            status: SessionStatus::Active,
            is_initializer: 0,
            started_at,
            completed_at: None,
            progress_notes: None,
            meta_id: meta_id.to_string(),
            source_db: "db.sqlite".to_string(),
            source_alias: "local".to_string(),
            agg_project_id: "local:p1".to_string(),
            display_status: None,
        }
    }

    fn make_aggregated_feature(updated_at: Option<i64>, meta_id: &str) -> AggregatedFeature {
        AggregatedFeature {
            id: meta_id.to_string(),
            project_id: "p1".to_string(),
            category: "general".to_string(),
            phase: 1,
            description: "test".to_string(),
            steps: None,
            depends_on: None,
            status: FeatureStatus::Pending,
            priority: 0,
            attempt_count: 0,
            last_error: None,
            updated_at,
            session_id: None,
            commit_hash: None,
            archive_reason: None,
            meta_id: meta_id.to_string(),
            source_db: "db.sqlite".to_string(),
            source_alias: "local".to_string(),
            agg_project_id: "local:p1".to_string(),
        }
    }

    #[test]
    fn activity_item_timestamp_commit() {
        let item = ActivityItem::Commit(make_aggregated_commit(1000, "local:c1"));
        assert_eq!(item.activity_timestamp(), 1000);
    }

    #[test]
    fn activity_item_timestamp_handoff() {
        let item = ActivityItem::Handoff(make_aggregated_handoff(2000, "local:h1"));
        assert_eq!(item.activity_timestamp(), 2000);
    }

    #[test]
    fn activity_item_timestamp_feature_error() {
        let item = ActivityItem::FeatureError(make_aggregated_feature_error(3000, "local:e1"));
        assert_eq!(item.activity_timestamp(), 3000);
    }

    #[test]
    fn activity_item_timestamp_quality_reflection() {
        let item = ActivityItem::QualityReflection(make_aggregated_quality_reflection(4000, "local:qr1"));
        assert_eq!(item.activity_timestamp(), 4000);
    }

    #[test]
    fn activity_item_timestamp_session_with_started_at() {
        let item = ActivityItem::Session(make_aggregated_session(Some(5000), "local:s1"));
        assert_eq!(item.activity_timestamp(), 5000);
    }

    #[test]
    fn activity_item_timestamp_session_no_started_at_returns_zero() {
        let item = ActivityItem::Session(make_aggregated_session(None, "local:s1"));
        assert_eq!(item.activity_timestamp(), 0);
    }

    #[test]
    fn activity_item_timestamp_feature_with_updated_at() {
        let item = ActivityItem::Feature(make_aggregated_feature(Some(6000), "local:f1"));
        assert_eq!(item.activity_timestamp(), 6000);
    }

    #[test]
    fn activity_item_timestamp_feature_no_updated_at_returns_zero() {
        let item = ActivityItem::Feature(make_aggregated_feature(None, "local:f1"));
        assert_eq!(item.activity_timestamp(), 0);
    }

    #[test]
    fn activity_item_meta_id_commit() {
        let item = ActivityItem::Commit(make_aggregated_commit(1000, "local:c-uuid"));
        assert_eq!(item.activity_meta_id(), "local:c-uuid");
    }

    #[test]
    fn activity_item_meta_id_handoff() {
        let item = ActivityItem::Handoff(make_aggregated_handoff(2000, "local:h-uuid"));
        assert_eq!(item.activity_meta_id(), "local:h-uuid");
    }

    #[test]
    fn activity_item_meta_id_feature_error() {
        let item = ActivityItem::FeatureError(make_aggregated_feature_error(3000, "local:e-uuid"));
        assert_eq!(item.activity_meta_id(), "local:e-uuid");
    }

    #[test]
    fn activity_item_meta_id_quality_reflection() {
        let item = ActivityItem::QualityReflection(make_aggregated_quality_reflection(4000, "local:qr-uuid"));
        assert_eq!(item.activity_meta_id(), "local:qr-uuid");
    }

    #[test]
    fn activity_item_meta_id_session() {
        let item = ActivityItem::Session(make_aggregated_session(Some(100), "local:s-uuid"));
        assert_eq!(item.activity_meta_id(), "local:s-uuid");
    }

    #[test]
    fn activity_item_meta_id_feature() {
        let item = ActivityItem::Feature(make_aggregated_feature(Some(100), "local:f-uuid"));
        assert_eq!(item.activity_meta_id(), "local:f-uuid");
    }

    // ---- ActivityItem serde tag ----

    #[test]
    fn activity_item_commit_serializes_with_kind_tag() {
        let item = ActivityItem::Commit(make_aggregated_commit(1000, "local:c1"));
        let json = serde_json::to_string(&item).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "commit", "Expected _kind=commit, got: {json}");
    }

    #[test]
    fn activity_item_handoff_serializes_with_kind_tag() {
        let item = ActivityItem::Handoff(make_aggregated_handoff(2000, "local:h1"));
        let json = serde_json::to_string(&item).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "handoff");
    }

    #[test]
    fn activity_item_feature_error_serializes_with_kind_tag() {
        let item = ActivityItem::FeatureError(make_aggregated_feature_error(3000, "local:e1"));
        let json = serde_json::to_string(&item).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "feature_error");
    }

    #[test]
    fn activity_item_quality_reflection_serializes_with_kind_tag() {
        let item = ActivityItem::QualityReflection(make_aggregated_quality_reflection(4000, "local:qr1"));
        let json = serde_json::to_string(&item).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "quality_reflection");
    }

    #[test]
    fn activity_item_session_serializes_with_kind_tag() {
        let item = ActivityItem::Session(make_aggregated_session(Some(5000), "local:s1"));
        let json = serde_json::to_string(&item).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "session");
    }

    #[test]
    fn activity_item_feature_serializes_with_kind_tag() {
        let item = ActivityItem::Feature(make_aggregated_feature(Some(6000), "local:f1"));
        let json = serde_json::to_string(&item).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["_kind"], "feature");
    }

    #[test]
    fn activity_item_roundtrip_deserialization() {
        let item = ActivityItem::Commit(make_aggregated_commit(9999, "local:c1"));
        let json = serde_json::to_string(&item).unwrap();
        let restored: ActivityItem = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.activity_timestamp(), 9999);
        assert_eq!(restored.activity_meta_id(), "local:c1");
        assert!(matches!(restored, ActivityItem::Commit(_)));
    }

    // ---- encode/decode_activity_cursor ----

    #[test]
    fn encode_activity_cursor_format() {
        let c = encode_activity_cursor(12345, "alias:some-uuid");
        assert_eq!(c, "12345:alias:some-uuid");
    }

    #[test]
    fn decode_activity_cursor_valid() {
        let c = "12345:alias:some-uuid";
        let result = decode_activity_cursor(c);
        assert_eq!(result, Some((12345, "alias:some-uuid".to_string())));
    }

    #[test]
    fn encode_decode_cursor_roundtrip() {
        let ts = 1_700_000_000;
        let meta_id = "work:uuid-abc-123";
        let encoded = encode_activity_cursor(ts, meta_id);
        let decoded = decode_activity_cursor(&encoded).unwrap();
        assert_eq!(decoded.0, ts);
        assert_eq!(decoded.1, meta_id);
    }

    #[test]
    fn decode_activity_cursor_zero_timestamp() {
        let c = "0:alias:id";
        let result = decode_activity_cursor(c);
        assert_eq!(result, Some((0, "alias:id".to_string())));
    }

    #[test]
    fn decode_activity_cursor_negative_timestamp() {
        // Negative timestamps are valid i64 values
        let c = "-1000:alias:id";
        let result = decode_activity_cursor(c);
        assert_eq!(result, Some((-1000, "alias:id".to_string())));
    }

    #[test]
    fn decode_activity_cursor_malformed_no_colon() {
        assert_eq!(decode_activity_cursor("nocolon"), None);
    }

    #[test]
    fn decode_activity_cursor_malformed_non_numeric_ts() {
        assert_eq!(decode_activity_cursor("notanumber:alias:id"), None);
    }

    #[test]
    fn decode_activity_cursor_empty_string() {
        assert_eq!(decode_activity_cursor(""), None);
    }

    // ---- ActivityFeedFilters serde ----

    #[test]
    fn activity_feed_filters_default_all_none() {
        let f = ActivityFeedFilters::default();
        assert!(f.source_alias.is_none());
        assert!(f.project_id.is_none());
        assert!(f.entity_kinds.is_none());
        assert!(f.limit.is_none());
        assert!(f.cursor.is_none());
    }

    #[test]
    fn activity_feed_filters_serializes_camel_case() {
        let f = ActivityFeedFilters {
            source_alias: Some("local".to_string()),
            project_id: Some("local:proj-1".to_string()),
            entity_kinds: Some(vec!["commit".to_string(), "handoff".to_string()]),
            limit: Some(10),
            cursor: Some("1000:alias:id".to_string()),
        };
        let json = serde_json::to_string(&f).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("sourceAlias").is_some(), "sourceAlias missing");
        assert!(v.get("projectId").is_some(), "projectId missing");
        assert!(v.get("entityKinds").is_some(), "entityKinds missing");
        assert_eq!(v["sourceAlias"], "local");
        assert_eq!(v["limit"], 10);
        let kinds = v["entityKinds"].as_array().unwrap();
        assert_eq!(kinds.len(), 2);
    }

    #[test]
    fn activity_feed_filters_roundtrip() {
        let f = ActivityFeedFilters {
            source_alias: None,
            project_id: Some("work:proj-abc".to_string()),
            entity_kinds: Some(vec!["feature".to_string()]),
            limit: Some(50),
            cursor: Some("99999:work:some-id".to_string()),
        };
        let json = serde_json::to_string(&f).unwrap();
        let restored: ActivityFeedFilters = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.project_id, Some("work:proj-abc".to_string()));
        assert_eq!(restored.limit, Some(50));
        assert_eq!(restored.cursor, Some("99999:work:some-id".to_string()));
        assert_eq!(restored.entity_kinds, Some(vec!["feature".to_string()]));
    }

    // ---- ActivityFeedPage serde ----

    #[test]
    fn activity_feed_page_serializes_camel_case() {
        let page = ActivityFeedPage {
            items: vec![],
            next_cursor: Some("1000:alias:id".to_string()),
            has_more: true,
        };
        let json = serde_json::to_string(&page).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(v.get("nextCursor").is_some(), "nextCursor key missing");
        assert!(v.get("hasMore").is_some(), "hasMore key missing");
        assert!(v.get("items").is_some(), "items key missing");
        assert_eq!(v["hasMore"], true);
        assert_eq!(v["nextCursor"], "1000:alias:id");
    }

    #[test]
    fn activity_feed_page_no_more_pages() {
        let page = ActivityFeedPage {
            items: vec![
                ActivityItem::Commit(make_aggregated_commit(1000, "local:c1")),
            ],
            next_cursor: None,
            has_more: false,
        };
        let json = serde_json::to_string(&page).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["hasMore"], false);
        assert!(v["nextCursor"].is_null());
        assert_eq!(v["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn activity_feed_page_items_contain_kind_tag() {
        let page = ActivityFeedPage {
            items: vec![
                ActivityItem::Commit(make_aggregated_commit(1000, "local:c1")),
                ActivityItem::Handoff(make_aggregated_handoff(900, "local:h1")),
            ],
            next_cursor: None,
            has_more: false,
        };
        let json = serde_json::to_string(&page).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let items = v["items"].as_array().unwrap();
        assert_eq!(items[0]["_kind"], "commit");
        assert_eq!(items[1]["_kind"], "handoff");
    }
}
