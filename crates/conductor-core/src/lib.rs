use std::collections::HashMap;

use serde::{Deserialize, Serialize};

// ===================
// ENUMS
// ===================

#[derive(Debug, Clone, Serialize, Deserialize)]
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
