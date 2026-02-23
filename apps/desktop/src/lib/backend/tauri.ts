import { invoke } from '@tauri-apps/api/core';
import type { IBackend } from './index.js';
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
// TauriBackend
// ===================
// Implements IBackend by invoking Tauri commands.
// Command name mapping follows the Rust fn names exactly.

class TauriBackend implements IBackend {
  // ---- Query methods (13) ----

  getProjects(filters: ProjectFilters): Promise<AggregatedProject[]> {
    return invoke('get_projects', { filters });
  }

  getFeatures(filters: FeatureFilters): Promise<AggregatedFeature[]> {
    return invoke('get_features', { filters });
  }

  getSessions(filters: SessionFilters): Promise<AggregatedSession[]> {
    return invoke('get_sessions', { filters });
  }

  getMemories(filters: MemoryFilters): Promise<AggregatedMemory[]> {
    return invoke('get_memories', { filters });
  }

  getMemoryAssociations(
    filters: MemoryAssociationFilters
  ): Promise<AggregatedMemoryAssociation[]> {
    return invoke('get_memory_associations', { filters });
  }

  getHandoffs(filters: HandoffFilters): Promise<AggregatedHandoff[]> {
    return invoke('get_handoffs', { filters });
  }

  getCommits(filters: CommitFilters): Promise<AggregatedCommit[]> {
    return invoke('get_commits', { filters });
  }

  getFeatureErrors(filters: FeatureErrorFilters): Promise<AggregatedFeatureError[]> {
    return invoke('get_feature_errors', { filters });
  }

  getQualityReflections(filters: QualityFilters): Promise<AggregatedQualityReflection[]> {
    return invoke('get_quality_reflections', { filters });
  }

  getStats(): Promise<DashboardStats> {
    return invoke('get_stats');
  }

  getActivityFeed(filters: ActivityFeedFilters): Promise<ActivityFeedPage> {
    return invoke('get_activity_feed', { filters });
  }

  // NOTE: Tauri command is `search_memories_cmd` (has _cmd suffix to avoid
  // potential naming conflicts)
  searchMemories(filters: MemorySearchFilters): Promise<MemorySearchResult[]> {
    return invoke('search_memories_cmd', { filters });
  }

  // NOTE: Tauri command is `search_global_cmd` (has _cmd suffix)
  searchGlobal(filters: GlobalSearchFilters): Promise<GlobalSearchResult[]> {
    return invoke('search_global_cmd', { filters });
  }

  // ---- Config methods (7) ----

  getConfig(): Promise<Config> {
    return invoke('get_config');
  }

  // NOTE: Tauri command expects snake_case `scan_paths` key (Rust fn param name)
  createConfig(scanPaths: string[]): Promise<Config> {
    return invoke('create_config', { scan_paths: scanPaths });
  }

  updateScanPaths(paths: string[]): Promise<Config> {
    return invoke('update_scan_paths', { paths });
  }

  addScanPath(path: string): Promise<Config> {
    return invoke('add_scan_path', { path });
  }

  removeScanPath(path: string): Promise<Config> {
    return invoke('remove_scan_path', { path });
  }

  updateTheme(theme: Theme): Promise<Config> {
    return invoke('update_theme', { theme });
  }

  updateSyncSettings(sync: UpdateSyncSettingsArgs): Promise<Config> {
    return invoke('update_sync_settings', { sync });
  }

  // ---- Cache / state methods (4) ----

  getCacheStats(): Promise<CacheStats> {
    return invoke('get_cache_stats');
  }

  clearCache(): Promise<void> {
    return invoke('clear_cache');
  }

  getDatabases(): Promise<DatabaseConnection[]> {
    return invoke('get_databases');
  }

  rescanDatabases(): Promise<DatabaseConnection[]> {
    return invoke('rescan_databases');
  }

  getSyncStatus(): Promise<SyncStatus> {
    return invoke('get_sync_status');
  }
}

// ===================
// Singleton export
// ===================
// Components should import `tauriBackend` rather than constructing TauriBackend directly.
export const tauriBackend: IBackend = new TauriBackend();
