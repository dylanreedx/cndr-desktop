import type {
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
} from '$lib/backend/types.js';

// ===================
// Query Key Factory
// ===================
// Follows the TkDodo pattern: each namespace has an `all` base key
// and scoped key functions that return `as const` tuples for precise invalidation.

export const queryKeys = {
  projects: {
    all: ['projects'] as const,
    list: (filters: ProjectFilters) => ['projects', 'list', filters] as const,
  },

  features: {
    all: ['features'] as const,
    list: (filters: FeatureFilters) => ['features', 'list', filters] as const,
  },

  sessions: {
    all: ['sessions'] as const,
    list: (filters: SessionFilters) => ['sessions', 'list', filters] as const,
  },

  memories: {
    all: ['memories'] as const,
    list: (filters: MemoryFilters) => ['memories', 'list', filters] as const,
    search: (filters: MemorySearchFilters) => ['memories', 'search', filters] as const,
  },

  memoryAssociations: {
    all: ['memoryAssociations'] as const,
    list: (filters: MemoryAssociationFilters) =>
      ['memoryAssociations', 'list', filters] as const,
  },

  handoffs: {
    all: ['handoffs'] as const,
    list: (filters: HandoffFilters) => ['handoffs', 'list', filters] as const,
  },

  commits: {
    all: ['commits'] as const,
    list: (filters: CommitFilters) => ['commits', 'list', filters] as const,
  },

  featureErrors: {
    all: ['featureErrors'] as const,
    list: (filters: FeatureErrorFilters) => ['featureErrors', 'list', filters] as const,
  },

  qualityReflections: {
    all: ['qualityReflections'] as const,
    list: (filters: QualityFilters) => ['qualityReflections', 'list', filters] as const,
  },

  stats: {
    all: ['stats'] as const,
    dashboard: () => ['stats', 'dashboard'] as const,
  },

  activityFeed: {
    all: ['activityFeed'] as const,
    list: (filters: ActivityFeedFilters) => ['activityFeed', 'list', filters] as const,
  },

  globalSearch: {
    all: ['globalSearch'] as const,
    results: (filters: GlobalSearchFilters) => ['globalSearch', 'results', filters] as const,
  },

  config: {
    all: ['config'] as const,
    current: () => ['config', 'current'] as const,
  },

  cacheStats: {
    all: ['cacheStats'] as const,
    current: () => ['cacheStats', 'current'] as const,
  },

  databases: {
    all: ['databases'] as const,
    list: () => ['databases', 'list'] as const,
  },
} as const;
