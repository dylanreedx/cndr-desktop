import type { FeatureFilters, FeatureStatus } from '$lib/backend/types.js';

// ===================
// Constants
// ===================

export const PAGE_SIZE = 25;

// All valid FeatureStatus values for filtering (excludes none/"all" sentinel)
export const ALL_FEATURE_STATUSES: FeatureStatus[] = [
  'pending',
  'in_progress',
  'passed',
  'failed',
  'blocked',
  'archived',
];

// Human-readable labels for each status
export const STATUS_LABELS: Record<FeatureStatus, string> = {
  pending: 'Pending',
  in_progress: 'In Progress',
  passed: 'Passed',
  failed: 'Failed',
  blocked: 'Blocked',
  archived: 'Archived',
};

// ===================
// FilterState
// ===================

export interface FilterState {
  /** FeatureStatus value or '' for "all statuses" */
  status: string;
  /** project._id value or '' for "all projects" */
  selectedProject: string;
  /** debounced search string */
  search: string;
  includeArchived: boolean;
}

// ===================
// buildFeaturesFilters
// ===================
// Maps a FilterState + currentPage to a FeatureFilters object ready for the query.
// Requests PAGE_SIZE + 1 rows so callers can detect whether a next page exists
// without a separate count query (sentinel trick).

export function buildFeaturesFilters(
  filterState: FilterState,
  currentPage: number
): FeatureFilters {
  return {
    status: filterState.status ? (filterState.status as FeatureStatus) : null,
    projectId: filterState.selectedProject || null,
    search: filterState.search || null,
    includeArchived: filterState.includeArchived || null,
    limit: PAGE_SIZE + 1,
    offset: currentPage * PAGE_SIZE,
  };
}

// ===================
// hasPrevPage
// ===================

export function hasPrevPage(currentPage: number): boolean {
  return currentPage > 0;
}

// ===================
// hasNextPage
// ===================
// Returns true when the backend returned more rows than PAGE_SIZE, meaning the
// +1 sentinel was included in the results.

export function hasNextPage(resultsLength: number, pageSize: number): boolean {
  return resultsLength > pageSize;
}
