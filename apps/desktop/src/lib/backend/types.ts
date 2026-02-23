// ===================
// ENUMS
// ===================

// All enums use snake_case values (Rust: #[serde(rename_all = "snake_case")])

export type SessionStatus = 'pending' | 'active' | 'completed';

export type FeatureStatus =
  | 'pending'
  | 'in_progress'
  | 'passed'
  | 'failed'
  | 'blocked'
  | 'archived';

export type MemoryRelation = 'updates' | 'contradicts' | 'related_to' | 'part_of';

export type ErrorType = 'test_failure' | 'build_error' | 'runtime_error' | 'blocked' | 'other';

export type ReflectionType = 'feature_complete' | 'session_complete' | 'handoff';

export type Theme = 'light' | 'dark' | 'system';

// ===================
// BASE ENTITY INTERFACES
// ===================
// No rename_all on these structs — fields are serialized as-is (snake_case)

export interface Project {
  id: string;
  name: string;
  project_type: string;
  workspace_path: string | null;
  depends_on: string | null; // JSON array string
  ready_threshold: number;
  created_at: number;
}

export interface Session {
  id: string;
  project_id: string;
  session_number: number;
  status: SessionStatus;
  is_initializer: number; // 0 | 1 (SQLite boolean)
  started_at: number | null;
  completed_at: number | null;
  progress_notes: string | null;
}

export interface Feature {
  id: string;
  project_id: string;
  category: string;
  phase: number;
  description: string;
  steps: string | null; // JSON array
  depends_on: string | null; // JSON array
  status: FeatureStatus;
  priority: number;
  attempt_count: number;
  last_error: string | null;
  updated_at: number | null;
  session_id: string | null;
  commit_hash: string | null;
  archive_reason: string | null;
}

export interface Memory {
  id: string;
  project_id: string | null;
  name: string;
  content: string;
  tags: string | null; // JSON array
  memory_type: string;
  importance: number;
  access_count: number;
  created_at: number;
  last_accessed_at: number | null;
}

export interface MemoryAssociation {
  id: string;
  source_id: string;
  target_id: string;
  relation: MemoryRelation;
  created_at: number;
}

export interface Handoff {
  id: string;
  project_id: string;
  session_id: string;
  current_task: string | null;
  next_steps: string | null; // JSON array
  blockers: string | null; // JSON array
  files_modified: string | null; // JSON array
  git_commit: string | null;
  created_at: number;
}

export interface Commit {
  id: string;
  feature_id: string;
  session_id: string;
  commit_hash: string;
  message: string | null;
  files_changed: string | null; // JSON array
  created_at: number;
}

export interface FeatureError {
  id: string;
  feature_id: string;
  session_id: string;
  error: string;
  error_type: ErrorType;
  stack_trace: string | null;
  attempt_number: number;
  created_at: number;
}

export interface QualityReflection {
  id: string;
  project_id: string;
  feature_id: string | null;
  session_id: string | null;
  handoff_id: string | null;
  reflection_type: ReflectionType;
  shortcuts_taken: string | null; // JSON array
  tests_skipped: string | null; // JSON array
  tests_removed: string | null; // JSON array
  known_limitations: string | null; // JSON array
  deferred_work: string | null; // JSON array
  technical_debt: string | null; // JSON array
  resolved: number; // 0 | 1 (SQLite boolean)
  resolved_at: number | null;
  resolved_notes: string | null;
  created_at: number;
}

// ===================
// AGGREGATED INTERFACES
// ===================
// Base entity fields (snake_case) + source metadata (_id, _sourceDb, _sourceAlias) + computed fields

export interface AggregatedProject extends Project {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _displayName: string;
}

export interface AggregatedSession extends Session {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _projectId: string;
  _displayStatus?: SessionStatus; // skip_serializing_if = Option::is_none
}

export interface AggregatedFeature extends Feature {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _projectId: string;
}

export interface AggregatedMemory extends Memory {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _projectId: string | null;
  _parsedTags: string[];
  _effectiveImportance: number;
  _isLegacy: boolean;
}

export interface AggregatedMemoryAssociation extends MemoryAssociation {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _sourceMemoryId: string;
  _targetMemoryId: string;
}

export interface AggregatedHandoff extends Handoff {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _projectId: string;
  _sessionId: string;
}

export interface AggregatedCommit extends Commit {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _featureId: string;
  _sessionId: string;
}

export interface AggregatedFeatureError extends FeatureError {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _featureId: string;
  _sessionId: string;
}

export interface AggregatedQualityReflection extends QualityReflection {
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  _projectId: string;
  _featureId?: string; // skip_serializing_if = Option::is_none
  _sessionId?: string; // skip_serializing_if = Option::is_none
}

// ===================
// FILTER INTERFACES
// ===================
// All filter types use camelCase (Rust: #[serde(rename_all = "camelCase")])

export interface ProjectFilters {
  sourceAlias?: string | null;
  projectType?: string | null;
  search?: string | null;
}

export interface FeatureFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  status?: FeatureStatus | null;
  includeArchived?: boolean | null;
  phase?: number | null;
  category?: string | null;
  search?: string | null;
  limit?: number | null;
  offset?: number | null;
}

export interface SessionFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  status?: SessionStatus | null;
  limit?: number | null;
}

export interface MemoryFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  tags?: string[] | null;
  memoryType?: string | null;
  minImportance?: number | null;
  limit?: number | null;
}

export interface MemoryAssociationFilters {
  sourceAlias?: string | null;
  memoryId?: string | null;
  relation?: MemoryRelation | null;
  limit?: number | null;
}

export interface HandoffFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  sessionId?: string | null;
  limit?: number | null;
}

export interface CommitFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  sessionId?: string | null;
  featureId?: string | null;
  limit?: number | null;
}

export interface FeatureErrorFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  sessionId?: string | null;
  featureId?: string | null;
  errorType?: ErrorType | null;
  limit?: number | null;
}

export interface QualityFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  includeResolved?: boolean | null;
  reflectionType?: ReflectionType | null;
  limit?: number | null;
}

export interface MemorySearchFilters {
  query: string;
  sourceAlias?: string | null;
  projectId?: string | null;
  limit?: number | null;
}

export interface GlobalSearchFilters {
  query: string;
  sourceAlias?: string | null;
  entityKinds?: string[] | null;
  perEntityLimit?: number | null;
}

export interface ActivityFeedFilters {
  sourceAlias?: string | null;
  projectId?: string | null;
  entityKinds?: string[] | null;
  limit?: number | null;
  cursor?: string | null;
}

// ===================
// CONFIG TYPES
// ===================
// SyncConfig uses camelCase with a special rename for cacheTTL (uppercase TTL)

export interface SyncConfig {
  defaultInterval: number;
  liveInterval: number;
  cacheTTL: number; // explicit rename = "cacheTTL" (NOT cacheTtl)
}

export interface Config {
  scanPaths: string[];
  scanDepth: number;
  excludePatterns: string[];
  sync: SyncConfig;
  theme: Theme;
}

// UpdateSyncSettingsArgs uses standard camelCase (rename_all = "camelCase" on DTO)
export interface UpdateSyncSettingsArgs {
  defaultInterval?: number | null;
  liveInterval?: number | null;
  cacheTtl?: number | null; // standard camelCase from rename_all (NOT cacheTTL)
}

// ===================
// RESULT TYPES
// ===================

export interface DashboardStats {
  totalProjects: number;
  totalFeatures: number;
  featuresByStatus: Record<string, number>;
  totalSessions: number;
  activeSessions: number;
  totalMemories: number;
  memoriesByType: Record<string, number>;
  totalAssociations: number;
  avgImportance: number;
  unresolvedIssues: number;
  databaseCount: number;
}

export interface CacheStats {
  size: number;
  hits: number;
  misses: number;
  hitRate: number;
}

export interface DatabaseConnection {
  path: string;
  alias: string;
  mtime: number;
  projectCount: number;
  isValid: boolean;
}

export interface MemorySearchResult extends AggregatedMemory {
  _rank: number;
  _searchMethod: string;
}

export interface SyncStatus {
  databaseCount: number;
  lastChangedAt: number | null;
}

export interface GlobalSearchResult {
  _entityKind: string;
  _rank: number;
  _searchMethod: string;
  _id: string;
  _sourceDb: string;
  _sourceAlias: string;
  entity: unknown;
}

// ActivityItem is a discriminated union on the _kind tag
// Rust: #[serde(tag = "_kind", rename_all = "snake_case")]
export type ActivityItem =
  | ({ _kind: 'commit' } & AggregatedCommit)
  | ({ _kind: 'handoff' } & AggregatedHandoff)
  | ({ _kind: 'feature_error' } & AggregatedFeatureError)
  | ({ _kind: 'quality_reflection' } & AggregatedQualityReflection)
  | ({ _kind: 'session' } & AggregatedSession)
  | ({ _kind: 'feature' } & AggregatedFeature);

export interface ActivityFeedPage {
  items: ActivityItem[];
  nextCursor: string | null;
  hasMore: boolean;
}
