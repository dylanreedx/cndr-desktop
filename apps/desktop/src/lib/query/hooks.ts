import { createQuery, createMutation, useQueryClient } from '@tanstack/svelte-query';
import { tauriBackend } from '$lib/backend/tauri.js';
import { queryKeys } from './keys.js';
import type {
  AggregatedProject,
  AggregatedFeature,
  AggregatedSession,
  AggregatedMemory,
  AggregatedMemoryAssociation,
  AggregatedHandoff,
  AggregatedCommit,
  AggregatedFeatureError,
  AggregatedQualityReflection,
  DashboardStats,
  ActivityFeedPage,
  MemorySearchResult,
  GlobalSearchResult,
  Config,
  CacheStats,
  DatabaseConnection,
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
  Theme,
  UpdateSyncSettingsArgs,
} from '$lib/backend/types.js';

// ===================
// Query Hooks (16)
// ===================
// Each hook is a plain exported function called inside a Svelte component script block.
// Options are passed as an arrow-function Accessor per TanStack v6 Svelte API.
// Error type is `string` (Tauri invoke rejects with plain strings).

export function createProjectsQuery(filters: ProjectFilters) {
  return createQuery<AggregatedProject[], string>(() => ({
    queryKey: queryKeys.projects.list(filters),
    queryFn: () => tauriBackend.getProjects(filters),
  }));
}

export function createFeaturesQuery(filters: FeatureFilters) {
  return createQuery<AggregatedFeature[], string>(() => ({
    queryKey: queryKeys.features.list(filters),
    queryFn: () => tauriBackend.getFeatures(filters),
  }));
}

export function createSessionsQuery(filters: SessionFilters) {
  return createQuery<AggregatedSession[], string>(() => ({
    queryKey: queryKeys.sessions.list(filters),
    queryFn: () => tauriBackend.getSessions(filters),
  }));
}

export function createMemoriesQuery(filters: MemoryFilters) {
  return createQuery<AggregatedMemory[], string>(() => ({
    queryKey: queryKeys.memories.list(filters),
    queryFn: () => tauriBackend.getMemories(filters),
  }));
}

export function createMemoryAssociationsQuery(filters: MemoryAssociationFilters) {
  return createQuery<AggregatedMemoryAssociation[], string>(() => ({
    queryKey: queryKeys.memoryAssociations.list(filters),
    queryFn: () => tauriBackend.getMemoryAssociations(filters),
  }));
}

export function createHandoffsQuery(filters: HandoffFilters) {
  return createQuery<AggregatedHandoff[], string>(() => ({
    queryKey: queryKeys.handoffs.list(filters),
    queryFn: () => tauriBackend.getHandoffs(filters),
  }));
}

export function createCommitsQuery(filters: CommitFilters) {
  return createQuery<AggregatedCommit[], string>(() => ({
    queryKey: queryKeys.commits.list(filters),
    queryFn: () => tauriBackend.getCommits(filters),
  }));
}

export function createFeatureErrorsQuery(filters: FeatureErrorFilters) {
  return createQuery<AggregatedFeatureError[], string>(() => ({
    queryKey: queryKeys.featureErrors.list(filters),
    queryFn: () => tauriBackend.getFeatureErrors(filters),
  }));
}

export function createQualityReflectionsQuery(filters: QualityFilters) {
  return createQuery<AggregatedQualityReflection[], string>(() => ({
    queryKey: queryKeys.qualityReflections.list(filters),
    queryFn: () => tauriBackend.getQualityReflections(filters),
  }));
}

export function createStatsQuery() {
  return createQuery<DashboardStats, string>(() => ({
    queryKey: queryKeys.stats.dashboard(),
    queryFn: () => tauriBackend.getStats(),
  }));
}

export function createActivityFeedQuery(filters: ActivityFeedFilters) {
  return createQuery<ActivityFeedPage, string>(() => ({
    queryKey: queryKeys.activityFeed.list(filters),
    queryFn: () => tauriBackend.getActivityFeed(filters),
  }));
}

export function createMemorySearchQuery(filters: MemorySearchFilters) {
  return createQuery<MemorySearchResult[], string>(() => ({
    queryKey: queryKeys.memories.search(filters),
    queryFn: () => tauriBackend.searchMemories(filters),
    enabled: filters.query.length > 0,
  }));
}

export function createGlobalSearchQuery(filters: GlobalSearchFilters) {
  return createQuery<GlobalSearchResult[], string>(() => ({
    queryKey: queryKeys.globalSearch.results(filters),
    queryFn: () => tauriBackend.searchGlobal(filters),
    enabled: filters.query.length > 0,
  }));
}

export function createConfigQuery() {
  return createQuery<Config, string>(() => ({
    queryKey: queryKeys.config.current(),
    queryFn: () => tauriBackend.getConfig(),
  }));
}

export function createCacheStatsQuery() {
  return createQuery<CacheStats, string>(() => ({
    queryKey: queryKeys.cacheStats.current(),
    queryFn: () => tauriBackend.getCacheStats(),
  }));
}

export function createDatabasesQuery() {
  return createQuery<DatabaseConnection[], string>(() => ({
    queryKey: queryKeys.databases.list(),
    queryFn: () => tauriBackend.getDatabases(),
  }));
}

// ===================
// Mutation Hooks (8)
// ===================
// Each mutation uses useQueryClient() for cache updates.
// Config mutations setQueryData for immediate optimistic updates and invalidate queryKeys.config.

export function createCreateConfigMutation() {
  const queryClient = useQueryClient();
  return createMutation<Config, string, string[]>(() => ({
    mutationFn: (scanPaths: string[]) => tauriBackend.createConfig(scanPaths),
    onSuccess: (data: Config) => {
      queryClient.setQueryData(queryKeys.config.current(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.config.all });
    },
  }));
}

export function createUpdateScanPathsMutation() {
  const queryClient = useQueryClient();
  return createMutation<Config, string, string[]>(() => ({
    mutationFn: (paths: string[]) => tauriBackend.updateScanPaths(paths),
    onSuccess: (data: Config) => {
      queryClient.setQueryData(queryKeys.config.current(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.config.all });
    },
  }));
}

export function createAddScanPathMutation() {
  const queryClient = useQueryClient();
  return createMutation<Config, string, string>(() => ({
    mutationFn: (path: string) => tauriBackend.addScanPath(path),
    onSuccess: (data: Config) => {
      queryClient.setQueryData(queryKeys.config.current(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.config.all });
    },
  }));
}

export function createRemoveScanPathMutation() {
  const queryClient = useQueryClient();
  return createMutation<Config, string, string>(() => ({
    mutationFn: (path: string) => tauriBackend.removeScanPath(path),
    onSuccess: (data: Config) => {
      queryClient.setQueryData(queryKeys.config.current(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.config.all });
    },
  }));
}

export function createUpdateThemeMutation() {
  const queryClient = useQueryClient();
  return createMutation<Config, string, Theme>(() => ({
    mutationFn: (theme: Theme) => tauriBackend.updateTheme(theme),
    onSuccess: (data: Config) => {
      queryClient.setQueryData(queryKeys.config.current(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.config.all });
    },
  }));
}

export function createUpdateSyncSettingsMutation() {
  const queryClient = useQueryClient();
  return createMutation<Config, string, UpdateSyncSettingsArgs>(() => ({
    mutationFn: (sync: UpdateSyncSettingsArgs) => tauriBackend.updateSyncSettings(sync),
    onSuccess: (data: Config) => {
      queryClient.setQueryData(queryKeys.config.current(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.config.all });
    },
  }));
}

export function createRescanDatabasesMutation() {
  const queryClient = useQueryClient();
  return createMutation<DatabaseConnection[], string, void>(() => ({
    mutationFn: () => tauriBackend.rescanDatabases(),
    onSuccess: (data: DatabaseConnection[]) => {
      queryClient.setQueryData(queryKeys.databases.list(), data);
      queryClient.invalidateQueries({ queryKey: queryKeys.databases.all });
    },
  }));
}

export function createClearCacheMutation() {
  const queryClient = useQueryClient();
  return createMutation<void, string, void>(() => ({
    mutationFn: () => tauriBackend.clearCache(),
    onSuccess: () => {
      queryClient.invalidateQueries();
    },
  }));
}
