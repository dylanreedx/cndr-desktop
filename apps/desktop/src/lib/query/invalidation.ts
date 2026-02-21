import { listen } from '@tauri-apps/api/event';
import type { QueryClient } from '@tanstack/svelte-query';
import { queryKeys } from './keys.js';

export interface DbChangedPayload {
  alias: string;
  path: string;
  kind: string;
}

export async function setupDbChangedListener(
  queryClient: QueryClient
): Promise<() => void> {
  return listen<DbChangedPayload>('conductor:db-changed', (_event) => {
    const namespaces = [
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
      queryKeys.databases.all,
      queryKeys.cacheStats.all,
    ];
    for (const queryKey of namespaces) {
      queryClient.invalidateQueries({ queryKey });
    }
  });
}
