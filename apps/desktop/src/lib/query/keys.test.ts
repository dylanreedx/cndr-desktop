import { describe, it, expect } from 'vitest';
import { queryKeys } from './keys.js';

// ============================================================
// Helper: verify that `all` is a prefix of the scoped key
// This is the critical TanStack Query invalidation property:
// queryClient.invalidateQueries({ queryKey: namespace.all })
// must match all queries in that namespace.
// ============================================================
function isPrefix(all: readonly string[], scoped: readonly unknown[]): boolean {
  if (scoped.length < all.length) return false;
  for (let i = 0; i < all.length; i++) {
    if (scoped[i] !== all[i]) return false;
  }
  return true;
}

describe('queryKeys', () => {
  // ============================================================
  // projects
  // ============================================================
  describe('projects', () => {
    it('all key is ["projects"]', () => {
      expect(queryKeys.projects.all).toEqual(['projects']);
    });

    it('list key contains the filter object', () => {
      const filters = { projectType: 'web', search: 'my-app' };
      const key = queryKeys.projects.list(filters);
      expect(key).toEqual(['projects', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.projects.list({ search: 'test' });
      expect(isPrefix(queryKeys.projects.all, key)).toBe(true);
    });

    it('different filters produce different keys', () => {
      const keyA = queryKeys.projects.list({ search: 'alpha' });
      const keyB = queryKeys.projects.list({ search: 'beta' });
      expect(keyA).not.toEqual(keyB);
    });

    it('identical filters produce equal keys', () => {
      const filters = { search: 'same', projectType: 'lib' };
      const keyA = queryKeys.projects.list(filters);
      const keyB = queryKeys.projects.list(filters);
      expect(keyA).toEqual(keyB);
    });
  });

  // ============================================================
  // features
  // ============================================================
  describe('features', () => {
    it('all key is ["features"]', () => {
      expect(queryKeys.features.all).toEqual(['features']);
    });

    it('list key has correct shape', () => {
      const filters = { status: 'in_progress' as const, limit: 10 };
      const key = queryKeys.features.list(filters);
      expect(key[0]).toBe('features');
      expect(key[1]).toBe('list');
      expect(key[2]).toBe(filters);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.features.list({ projectId: 'proj-1' });
      expect(isPrefix(queryKeys.features.all, key)).toBe(true);
    });

    it('different filters produce different keys', () => {
      const keyA = queryKeys.features.list({ projectId: 'proj-1' });
      const keyB = queryKeys.features.list({ projectId: 'proj-2' });
      expect(keyA).not.toEqual(keyB);
    });
  });

  // ============================================================
  // sessions
  // ============================================================
  describe('sessions', () => {
    it('all key is ["sessions"]', () => {
      expect(queryKeys.sessions.all).toEqual(['sessions']);
    });

    it('list key has correct shape', () => {
      const filters = { status: 'active' as const };
      const key = queryKeys.sessions.list(filters);
      expect(key).toEqual(['sessions', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.sessions.list({ projectId: 'proj-1' });
      expect(isPrefix(queryKeys.sessions.all, key)).toBe(true);
    });
  });

  // ============================================================
  // memories
  // ============================================================
  describe('memories', () => {
    it('all key is ["memories"]', () => {
      expect(queryKeys.memories.all).toEqual(['memories']);
    });

    it('list key has correct shape', () => {
      const filters = { memoryType: 'pattern', minImportance: 0.5 };
      const key = queryKeys.memories.list(filters);
      expect(key).toEqual(['memories', 'list', filters]);
    });

    it('search key has correct shape', () => {
      const filters = { query: 'TanStack Query', limit: 5 };
      const key = queryKeys.memories.search(filters);
      expect(key).toEqual(['memories', 'search', filters]);
    });

    it('list and search keys are distinct', () => {
      const listKey = queryKeys.memories.list({ memoryType: 'x' });
      const searchKey = queryKeys.memories.search({ query: 'x' });
      expect(listKey[1]).toBe('list');
      expect(searchKey[1]).toBe('search');
      expect(listKey).not.toEqual(searchKey);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.memories.list({});
      expect(isPrefix(queryKeys.memories.all, key)).toBe(true);
    });

    it('search key starts with all key', () => {
      const key = queryKeys.memories.search({ query: 'hello' });
      expect(isPrefix(queryKeys.memories.all, key)).toBe(true);
    });

    it('different list filters produce different keys', () => {
      const keyA = queryKeys.memories.list({ tags: ['pattern'] });
      const keyB = queryKeys.memories.list({ tags: ['decision'] });
      expect(keyA).not.toEqual(keyB);
    });

    it('different search queries produce different keys', () => {
      const keyA = queryKeys.memories.search({ query: 'foo' });
      const keyB = queryKeys.memories.search({ query: 'bar' });
      expect(keyA).not.toEqual(keyB);
    });
  });

  // ============================================================
  // memoryAssociations
  // ============================================================
  describe('memoryAssociations', () => {
    it('all key is ["memoryAssociations"]', () => {
      expect(queryKeys.memoryAssociations.all).toEqual(['memoryAssociations']);
    });

    it('list key has correct shape', () => {
      const filters = { memoryId: 'mem-1', relation: 'updates' as const };
      const key = queryKeys.memoryAssociations.list(filters);
      expect(key).toEqual(['memoryAssociations', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.memoryAssociations.list({ memoryId: 'mem-1' });
      expect(isPrefix(queryKeys.memoryAssociations.all, key)).toBe(true);
    });
  });

  // ============================================================
  // handoffs
  // ============================================================
  describe('handoffs', () => {
    it('all key is ["handoffs"]', () => {
      expect(queryKeys.handoffs.all).toEqual(['handoffs']);
    });

    it('list key has correct shape', () => {
      const filters = { projectId: 'proj-1', limit: 20 };
      const key = queryKeys.handoffs.list(filters);
      expect(key).toEqual(['handoffs', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.handoffs.list({});
      expect(isPrefix(queryKeys.handoffs.all, key)).toBe(true);
    });
  });

  // ============================================================
  // commits
  // ============================================================
  describe('commits', () => {
    it('all key is ["commits"]', () => {
      expect(queryKeys.commits.all).toEqual(['commits']);
    });

    it('list key has correct shape', () => {
      const filters = { featureId: 'feat-1', sessionId: 'sess-1' };
      const key = queryKeys.commits.list(filters);
      expect(key).toEqual(['commits', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.commits.list({});
      expect(isPrefix(queryKeys.commits.all, key)).toBe(true);
    });
  });

  // ============================================================
  // featureErrors
  // ============================================================
  describe('featureErrors', () => {
    it('all key is ["featureErrors"]', () => {
      expect(queryKeys.featureErrors.all).toEqual(['featureErrors']);
    });

    it('list key has correct shape', () => {
      const filters = { errorType: 'test_failure' as const, limit: 5 };
      const key = queryKeys.featureErrors.list(filters);
      expect(key).toEqual(['featureErrors', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.featureErrors.list({});
      expect(isPrefix(queryKeys.featureErrors.all, key)).toBe(true);
    });
  });

  // ============================================================
  // qualityReflections
  // ============================================================
  describe('qualityReflections', () => {
    it('all key is ["qualityReflections"]', () => {
      expect(queryKeys.qualityReflections.all).toEqual(['qualityReflections']);
    });

    it('list key has correct shape', () => {
      const filters = { includeResolved: false, reflectionType: 'handoff' as const };
      const key = queryKeys.qualityReflections.list(filters);
      expect(key).toEqual(['qualityReflections', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.qualityReflections.list({});
      expect(isPrefix(queryKeys.qualityReflections.all, key)).toBe(true);
    });
  });

  // ============================================================
  // stats
  // ============================================================
  describe('stats', () => {
    it('all key is ["stats"]', () => {
      expect(queryKeys.stats.all).toEqual(['stats']);
    });

    it('dashboard key is ["stats", "dashboard"]', () => {
      expect(queryKeys.stats.dashboard()).toEqual(['stats', 'dashboard']);
    });

    it('dashboard key starts with all key', () => {
      expect(isPrefix(queryKeys.stats.all, queryKeys.stats.dashboard())).toBe(true);
    });

    it('dashboard() returns a new tuple each call but values are equal', () => {
      const keyA = queryKeys.stats.dashboard();
      const keyB = queryKeys.stats.dashboard();
      expect(keyA).toEqual(keyB);
    });
  });

  // ============================================================
  // activityFeed
  // ============================================================
  describe('activityFeed', () => {
    it('all key is ["activityFeed"]', () => {
      expect(queryKeys.activityFeed.all).toEqual(['activityFeed']);
    });

    it('list key has correct shape', () => {
      const filters = { projectId: 'proj-1', limit: 30, cursor: 'cursor-abc' };
      const key = queryKeys.activityFeed.list(filters);
      expect(key).toEqual(['activityFeed', 'list', filters]);
    });

    it('list key starts with all key', () => {
      const key = queryKeys.activityFeed.list({});
      expect(isPrefix(queryKeys.activityFeed.all, key)).toBe(true);
    });

    it('different cursors produce different keys', () => {
      const keyA = queryKeys.activityFeed.list({ cursor: 'cursor-1' });
      const keyB = queryKeys.activityFeed.list({ cursor: 'cursor-2' });
      expect(keyA).not.toEqual(keyB);
    });
  });

  // ============================================================
  // globalSearch
  // ============================================================
  describe('globalSearch', () => {
    it('all key is ["globalSearch"]', () => {
      expect(queryKeys.globalSearch.all).toEqual(['globalSearch']);
    });

    it('results key has correct shape', () => {
      const filters = { query: 'conductor', entityKinds: ['feature', 'memory'] };
      const key = queryKeys.globalSearch.results(filters);
      expect(key).toEqual(['globalSearch', 'results', filters]);
    });

    it('results key starts with all key', () => {
      const key = queryKeys.globalSearch.results({ query: 'test' });
      expect(isPrefix(queryKeys.globalSearch.all, key)).toBe(true);
    });

    it('different queries produce different keys', () => {
      const keyA = queryKeys.globalSearch.results({ query: 'alpha' });
      const keyB = queryKeys.globalSearch.results({ query: 'beta' });
      expect(keyA).not.toEqual(keyB);
    });
  });

  // ============================================================
  // config
  // ============================================================
  describe('config', () => {
    it('all key is ["config"]', () => {
      expect(queryKeys.config.all).toEqual(['config']);
    });

    it('current key is ["config", "current"]', () => {
      expect(queryKeys.config.current()).toEqual(['config', 'current']);
    });

    it('current key starts with all key', () => {
      expect(isPrefix(queryKeys.config.all, queryKeys.config.current())).toBe(true);
    });
  });

  // ============================================================
  // cacheStats
  // ============================================================
  describe('cacheStats', () => {
    it('all key is ["cacheStats"]', () => {
      expect(queryKeys.cacheStats.all).toEqual(['cacheStats']);
    });

    it('current key is ["cacheStats", "current"]', () => {
      expect(queryKeys.cacheStats.current()).toEqual(['cacheStats', 'current']);
    });

    it('current key starts with all key', () => {
      expect(isPrefix(queryKeys.cacheStats.all, queryKeys.cacheStats.current())).toBe(true);
    });
  });

  // ============================================================
  // databases
  // ============================================================
  describe('databases', () => {
    it('all key is ["databases"]', () => {
      expect(queryKeys.databases.all).toEqual(['databases']);
    });

    it('list key is ["databases", "list"]', () => {
      expect(queryKeys.databases.list()).toEqual(['databases', 'list']);
    });

    it('list key starts with all key', () => {
      expect(isPrefix(queryKeys.databases.all, queryKeys.databases.list())).toBe(true);
    });
  });

  // ============================================================
  // Cross-namespace isolation: all.all keys are distinct
  // ============================================================
  describe('cross-namespace isolation', () => {
    it('all namespace roots are unique', () => {
      const roots = [
        queryKeys.projects.all[0],
        queryKeys.features.all[0],
        queryKeys.sessions.all[0],
        queryKeys.memories.all[0],
        queryKeys.memoryAssociations.all[0],
        queryKeys.handoffs.all[0],
        queryKeys.commits.all[0],
        queryKeys.featureErrors.all[0],
        queryKeys.qualityReflections.all[0],
        queryKeys.stats.all[0],
        queryKeys.activityFeed.all[0],
        queryKeys.globalSearch.all[0],
        queryKeys.config.all[0],
        queryKeys.cacheStats.all[0],
        queryKeys.databases.all[0],
      ];
      const unique = new Set(roots);
      expect(unique.size).toBe(roots.length);
    });

    it('keys from different namespaces are not equal', () => {
      const filters = {};
      const projectsKey = queryKeys.projects.list(filters as any);
      const featuresKey = queryKeys.features.list(filters as any);
      expect(projectsKey).not.toEqual(featuresKey);
    });
  });

  // ============================================================
  // Key structure: all scoped keys have at least 3 elements
  // (namespace, operation, filters/nothing)
  // ============================================================
  describe('key structure invariants', () => {
    it('all list keys have exactly 3 elements', () => {
      const listKeys = [
        queryKeys.projects.list({}),
        queryKeys.features.list({}),
        queryKeys.sessions.list({}),
        queryKeys.memories.list({}),
        queryKeys.memoryAssociations.list({}),
        queryKeys.handoffs.list({}),
        queryKeys.commits.list({}),
        queryKeys.featureErrors.list({}),
        queryKeys.qualityReflections.list({}),
        queryKeys.activityFeed.list({}),
      ];
      for (const key of listKeys) {
        expect(key).toHaveLength(3);
      }
    });

    it('all zero-arg scoped keys have exactly 2 elements', () => {
      const scalarKeys = [
        queryKeys.stats.dashboard(),
        queryKeys.config.current(),
        queryKeys.cacheStats.current(),
        queryKeys.databases.list(),
      ];
      for (const key of scalarKeys) {
        expect(key).toHaveLength(2);
      }
    });

    it('all `all` keys have exactly 1 element', () => {
      const allKeys = [
        queryKeys.projects.all,
        queryKeys.features.all,
        queryKeys.sessions.all,
        queryKeys.memories.all,
        queryKeys.memoryAssociations.all,
        queryKeys.handoffs.all,
        queryKeys.commits.all,
        queryKeys.featureErrors.all,
        queryKeys.qualityReflections.all,
        queryKeys.stats.all,
        queryKeys.activityFeed.all,
        queryKeys.globalSearch.all,
        queryKeys.config.all,
        queryKeys.cacheStats.all,
        queryKeys.databases.all,
      ];
      for (const key of allKeys) {
        expect(key).toHaveLength(1);
      }
    });
  });
});
