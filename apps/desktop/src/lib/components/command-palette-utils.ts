import type { GlobalSearchResult } from '$lib/backend/types.js';

export const entityKindOrder = ['project', 'feature', 'session', 'memory', 'error'];

export function labelForKind(kind: string): string {
  const labels: Record<string, string> = {
    project: 'Projects',
    feature: 'Features',
    session: 'Sessions',
    memory: 'Memories',
    error: 'Errors',
  };
  return labels[kind] ?? kind.charAt(0).toUpperCase() + kind.slice(1);
}

export function routeForResult(result: GlobalSearchResult): string {
  switch (result._entityKind) {
    case 'project':
      return `/projects/${encodeURIComponent(result._id)}`;
    case 'feature':
      return `/features/${encodeURIComponent(result._id)}`;
    case 'session':
      return `/projects`; // sessions shown in project context
    case 'memory':
      return `/memories/${encodeURIComponent(result._id)}`;
    case 'error':
      return `/quality`;
    default:
      return '/';
  }
}

export function displayLabel(result: GlobalSearchResult): string {
  // Only use underscore-prefixed metadata fields — entity is unknown
  return result._id;
}

export function groupResultsByKind(
  results: GlobalSearchResult[],
): Record<string, GlobalSearchResult[]> {
  const groups: Record<string, GlobalSearchResult[]> = {};
  for (const result of results) {
    if (!groups[result._entityKind]) {
      groups[result._entityKind] = [];
    }
    groups[result._entityKind].push(result);
  }
  return groups;
}

export function sortKinds(kinds: string[]): string[] {
  return [
    ...entityKindOrder.filter((k) => kinds.includes(k)),
    ...kinds.filter((k) => !entityKindOrder.includes(k)),
  ];
}
