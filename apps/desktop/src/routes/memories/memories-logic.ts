import type { MemoryFilters, MemorySearchFilters } from '$lib/backend/types.js';

// ===================
// Constants
// ===================

export const MEMORIES_LIMIT = 100;

export const SEARCH_DEBOUNCE_MS = 300;
export const SEARCH_MIN_LENGTH = 2;

export const ALL_MEMORY_TYPES: string[] = [
  'general',
  'pattern',
  'decision',
  'gotcha',
  'preference',
  'architecture',
  'convention',
];

export const MEMORY_TYPE_LABELS: Record<string, string> = {
  general: 'General',
  pattern: 'Pattern',
  decision: 'Decision',
  gotcha: 'Gotcha',
  preference: 'Preference',
  architecture: 'Architecture',
  convention: 'Convention',
};

// ===================
// MemoriesFilterState
// ===================

export interface MemoriesFilterState {
  /** memory_type value or '' for "all types" */
  memoryType: string;
}

// ===================
// buildBrowseFilters
// ===================
// Maps a MemoriesFilterState to a MemoryFilters object ready for the browse query.

export function buildBrowseFilters(state: MemoriesFilterState): MemoryFilters {
  return {
    memoryType: state.memoryType || null,
    limit: MEMORIES_LIMIT,
  };
}

// ===================
// buildSearchFilters
// ===================
// Maps a search query string to a MemorySearchFilters object.

export function buildSearchFilters(query: string): MemorySearchFilters {
  return {
    query,
    limit: MEMORIES_LIMIT,
  };
}

// ===================
// isSearchMode
// ===================
// Returns true when the query meets the minimum length to trigger search.

export function isSearchMode(query: string): boolean {
  return query.length >= SEARCH_MIN_LENGTH;
}

// ===================
// memoryTypeLabel
// ===================
// Returns a human-readable label for a memory type, falling back to the raw value.

export function memoryTypeLabel(type: string): string {
  return MEMORY_TYPE_LABELS[type] ?? type;
}

// ===================
// importanceDotClass
// ===================
// Returns a Tailwind background class for an importance level dot indicator.

export function importanceDotClass(level: string): string {
  switch (level) {
    case 'critical':
      return 'bg-red-500';
    case 'high':
      return 'bg-orange-500';
    case 'medium':
      return 'bg-yellow-500';
    default:
      return 'bg-muted-foreground';
  }
}
