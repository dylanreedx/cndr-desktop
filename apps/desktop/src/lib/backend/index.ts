// Re-export all types for consumers to import from a single location
export type {
  // Enums
  SessionStatus,
  FeatureStatus,
  MemoryRelation,
  ErrorType,
  ReflectionType,
  Theme,
  // Base entity interfaces
  Project,
  Session,
  Feature,
  Memory,
  MemoryAssociation,
  Handoff,
  Commit,
  FeatureError,
  QualityReflection,
  // Aggregated interfaces
  AggregatedProject,
  AggregatedSession,
  AggregatedFeature,
  AggregatedMemory,
  AggregatedMemoryAssociation,
  AggregatedHandoff,
  AggregatedCommit,
  AggregatedFeatureError,
  AggregatedQualityReflection,
  // Filter interfaces
  ProjectFilters,
  FeatureFilters,
  SessionFilters,
  MemoryFilters,
  MemoryAssociationFilters,
  HandoffFilters,
  CommitFilters,
  FeatureErrorFilters,
  QualityFilters,
  MemorySearchFilters,
  GlobalSearchFilters,
  ActivityFeedFilters,
  // Config types
  SyncConfig,
  Config,
  UpdateSyncSettingsArgs,
  // Result types
  DashboardStats,
  CacheStats,
  DatabaseConnection,
  MemorySearchResult,
  GlobalSearchResult,
  ActivityItem,
  ActivityFeedPage,
  SyncStatus,
} from './types.js';

import type {
  AggregatedProject,
  AggregatedSession,
  AggregatedFeature,
  AggregatedMemory,
  AggregatedMemoryAssociation,
  AggregatedHandoff,
  AggregatedCommit,
  AggregatedFeatureError,
  AggregatedQualityReflection,
  ProjectFilters,
  FeatureFilters,
  SessionFilters,
  MemoryFilters,
  MemoryAssociationFilters,
  HandoffFilters,
  CommitFilters,
  FeatureErrorFilters,
  QualityFilters,
  MemorySearchFilters,
  GlobalSearchFilters,
  ActivityFeedFilters,
  Config,
  UpdateSyncSettingsArgs,
  Theme,
  DashboardStats,
  CacheStats,
  DatabaseConnection,
  MemorySearchResult,
  GlobalSearchResult,
  ActivityFeedPage,
  SyncStatus,
} from './types.js';

// ===================
// IBackend Interface
// ===================
// All methods return Promise<T>.
// 13 query methods, 7 config methods, 4 cache/state methods.

export interface IBackend {
  // ---- Query methods (13) ----

  /** Fetch aggregated projects across all connected databases. */
  getProjects(filters: ProjectFilters): Promise<AggregatedProject[]>;

  /** Fetch aggregated features across all connected databases. */
  getFeatures(filters: FeatureFilters): Promise<AggregatedFeature[]>;

  /** Fetch aggregated sessions across all connected databases. */
  getSessions(filters: SessionFilters): Promise<AggregatedSession[]>;

  /** Fetch aggregated memories across all connected databases. */
  getMemories(filters: MemoryFilters): Promise<AggregatedMemory[]>;

  /** Fetch aggregated memory associations across all connected databases. */
  getMemoryAssociations(filters: MemoryAssociationFilters): Promise<AggregatedMemoryAssociation[]>;

  /** Fetch aggregated handoffs across all connected databases. */
  getHandoffs(filters: HandoffFilters): Promise<AggregatedHandoff[]>;

  /** Fetch aggregated commits across all connected databases. */
  getCommits(filters: CommitFilters): Promise<AggregatedCommit[]>;

  /** Fetch aggregated feature errors across all connected databases. */
  getFeatureErrors(filters: FeatureErrorFilters): Promise<AggregatedFeatureError[]>;

  /** Fetch aggregated quality reflections across all connected databases. */
  getQualityReflections(filters: QualityFilters): Promise<AggregatedQualityReflection[]>;

  /** Fetch aggregated dashboard statistics. */
  getStats(): Promise<DashboardStats>;

  /** Fetch a paginated activity feed. */
  getActivityFeed(filters: ActivityFeedFilters): Promise<ActivityFeedPage>;

  /** Search memories using text/vector hybrid search. */
  searchMemories(filters: MemorySearchFilters): Promise<MemorySearchResult[]>;

  /** Perform a global cross-entity search. */
  searchGlobal(filters: GlobalSearchFilters): Promise<GlobalSearchResult[]>;

  // ---- Config methods (7) ----

  /** Load the current application configuration. */
  getConfig(): Promise<Config>;

  /** Create an initial configuration with the given scan paths. */
  createConfig(scanPaths: string[]): Promise<Config>;

  /** Replace the full list of scan paths. */
  updateScanPaths(paths: string[]): Promise<Config>;

  /** Add a single scan path to the configuration. */
  addScanPath(path: string): Promise<Config>;

  /** Remove a single scan path from the configuration. */
  removeScanPath(path: string): Promise<Config>;

  /** Update the UI theme. */
  updateTheme(theme: Theme): Promise<Config>;

  /** Update sync/polling settings. */
  updateSyncSettings(sync: UpdateSyncSettingsArgs): Promise<Config>;

  // ---- Cache / state methods (4) ----

  /** Get current cache performance statistics. */
  getCacheStats(): Promise<CacheStats>;

  /** Clear the entire query cache. */
  clearCache(): Promise<void>;

  /** Get the list of connected database files with metadata. */
  getDatabases(): Promise<DatabaseConnection[]>;

  /** Rescan all configured paths for conductor databases and reload connections. */
  rescanDatabases(): Promise<DatabaseConnection[]>;

  /** Get the current sync status (database count and last change timestamp). */
  getSyncStatus(): Promise<SyncStatus>;
}
