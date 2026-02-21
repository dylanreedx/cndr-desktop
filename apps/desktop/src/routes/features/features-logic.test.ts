import { describe, it, expect } from 'vitest';
import {
  PAGE_SIZE,
  ALL_FEATURE_STATUSES,
  STATUS_LABELS,
  buildFeaturesFilters,
  hasPrevPage,
  hasNextPage,
} from './features-logic.js';
import type { FilterState } from './features-logic.js';
import type { FeatureStatus } from '$lib/backend/types.js';

// =============================================================================
// Helpers
// =============================================================================

function makeFilterState(overrides: Partial<FilterState> = {}): FilterState {
  return {
    status: '',
    selectedProject: '',
    search: '',
    includeArchived: false,
    ...overrides,
  };
}

// =============================================================================
// PAGE_SIZE
// =============================================================================

describe('PAGE_SIZE', () => {
  it('is exactly 25', () => {
    expect(PAGE_SIZE).toBe(25);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(PAGE_SIZE)).toBe(true);
    expect(PAGE_SIZE).toBeGreaterThan(0);
  });
});

// =============================================================================
// ALL_FEATURE_STATUSES
// =============================================================================

describe('ALL_FEATURE_STATUSES', () => {
  it('contains exactly 6 statuses', () => {
    expect(ALL_FEATURE_STATUSES).toHaveLength(6);
  });

  it('contains "pending"', () => {
    expect(ALL_FEATURE_STATUSES).toContain('pending');
  });

  it('contains "in_progress"', () => {
    expect(ALL_FEATURE_STATUSES).toContain('in_progress');
  });

  it('contains "passed"', () => {
    expect(ALL_FEATURE_STATUSES).toContain('passed');
  });

  it('contains "failed"', () => {
    expect(ALL_FEATURE_STATUSES).toContain('failed');
  });

  it('contains "blocked"', () => {
    expect(ALL_FEATURE_STATUSES).toContain('blocked');
  });

  it('contains "archived"', () => {
    expect(ALL_FEATURE_STATUSES).toContain('archived');
  });

  it('has no duplicate values', () => {
    const unique = new Set(ALL_FEATURE_STATUSES);
    expect(unique.size).toBe(ALL_FEATURE_STATUSES.length);
  });

  it('contains only valid FeatureStatus string values', () => {
    const valid: FeatureStatus[] = ['pending', 'in_progress', 'passed', 'failed', 'blocked', 'archived'];
    for (const status of ALL_FEATURE_STATUSES) {
      expect(valid).toContain(status);
    }
  });

  it('is an array (not a Set or other iterable)', () => {
    expect(Array.isArray(ALL_FEATURE_STATUSES)).toBe(true);
  });
});

// =============================================================================
// STATUS_LABELS
// =============================================================================

describe('STATUS_LABELS', () => {
  it('has a label for "pending"', () => {
    expect(STATUS_LABELS['pending']).toBeDefined();
  });

  it('has a label for "in_progress"', () => {
    expect(STATUS_LABELS['in_progress']).toBeDefined();
  });

  it('has a label for "passed"', () => {
    expect(STATUS_LABELS['passed']).toBeDefined();
  });

  it('has a label for "failed"', () => {
    expect(STATUS_LABELS['failed']).toBeDefined();
  });

  it('has a label for "blocked"', () => {
    expect(STATUS_LABELS['blocked']).toBeDefined();
  });

  it('has a label for "archived"', () => {
    expect(STATUS_LABELS['archived']).toBeDefined();
  });

  it('"pending" label is "Pending"', () => {
    expect(STATUS_LABELS['pending']).toBe('Pending');
  });

  it('"in_progress" label is "In Progress"', () => {
    expect(STATUS_LABELS['in_progress']).toBe('In Progress');
  });

  it('"passed" label is "Passed"', () => {
    expect(STATUS_LABELS['passed']).toBe('Passed');
  });

  it('"failed" label is "Failed"', () => {
    expect(STATUS_LABELS['failed']).toBe('Failed');
  });

  it('"blocked" label is "Blocked"', () => {
    expect(STATUS_LABELS['blocked']).toBe('Blocked');
  });

  it('"archived" label is "Archived"', () => {
    expect(STATUS_LABELS['archived']).toBe('Archived');
  });

  it('no label is an empty string', () => {
    for (const status of ALL_FEATURE_STATUSES) {
      expect(STATUS_LABELS[status]).not.toBe('');
    }
  });

  it('every status in ALL_FEATURE_STATUSES has a corresponding label', () => {
    for (const status of ALL_FEATURE_STATUSES) {
      expect(STATUS_LABELS[status]).toBeDefined();
      expect(typeof STATUS_LABELS[status]).toBe('string');
      expect(STATUS_LABELS[status].length).toBeGreaterThan(0);
    }
  });
});

// =============================================================================
// buildFeaturesFilters
// =============================================================================

describe('buildFeaturesFilters', () => {
  // ---------------------------------------------------------------------------
  // limit — sentinel trick (PAGE_SIZE + 1)
  // ---------------------------------------------------------------------------

  it('sets limit to PAGE_SIZE + 1 (26)', () => {
    const result = buildFeaturesFilters(makeFilterState(), 0);
    expect(result.limit).toBe(PAGE_SIZE + 1);
  });

  it('limit is always PAGE_SIZE + 1 regardless of page', () => {
    expect(buildFeaturesFilters(makeFilterState(), 0).limit).toBe(PAGE_SIZE + 1);
    expect(buildFeaturesFilters(makeFilterState(), 5).limit).toBe(PAGE_SIZE + 1);
    expect(buildFeaturesFilters(makeFilterState(), 100).limit).toBe(PAGE_SIZE + 1);
  });

  // ---------------------------------------------------------------------------
  // offset — page * PAGE_SIZE
  // ---------------------------------------------------------------------------

  it('sets offset to 0 on page 0', () => {
    const result = buildFeaturesFilters(makeFilterState(), 0);
    expect(result.offset).toBe(0);
  });

  it('sets offset to PAGE_SIZE on page 1', () => {
    const result = buildFeaturesFilters(makeFilterState(), 1);
    expect(result.offset).toBe(PAGE_SIZE);
  });

  it('sets offset to 2 * PAGE_SIZE on page 2', () => {
    const result = buildFeaturesFilters(makeFilterState(), 2);
    expect(result.offset).toBe(2 * PAGE_SIZE);
  });

  it('sets offset to currentPage * PAGE_SIZE for arbitrary pages', () => {
    const page = 7;
    const result = buildFeaturesFilters(makeFilterState(), page);
    expect(result.offset).toBe(page * PAGE_SIZE);
  });

  it('sets offset to 10 * PAGE_SIZE on page 10', () => {
    const result = buildFeaturesFilters(makeFilterState(), 10);
    expect(result.offset).toBe(10 * PAGE_SIZE);
  });

  // ---------------------------------------------------------------------------
  // status — empty string → null, specific status → that status
  // ---------------------------------------------------------------------------

  it('sets status to null when filterState.status is empty string (all statuses)', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: '' }), 0);
    expect(result.status).toBeNull();
  });

  it('sets status to "pending" when filterState.status is "pending"', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: 'pending' }), 0);
    expect(result.status).toBe('pending');
  });

  it('sets status to "in_progress" when filterState.status is "in_progress"', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: 'in_progress' }), 0);
    expect(result.status).toBe('in_progress');
  });

  it('sets status to "passed" when filterState.status is "passed"', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: 'passed' }), 0);
    expect(result.status).toBe('passed');
  });

  it('sets status to "failed" when filterState.status is "failed"', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: 'failed' }), 0);
    expect(result.status).toBe('failed');
  });

  it('sets status to "blocked" when filterState.status is "blocked"', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: 'blocked' }), 0);
    expect(result.status).toBe('blocked');
  });

  it('sets status to "archived" when filterState.status is "archived"', () => {
    const result = buildFeaturesFilters(makeFilterState({ status: 'archived' }), 0);
    expect(result.status).toBe('archived');
  });

  // ---------------------------------------------------------------------------
  // projectId — empty string → null, specific id → that id
  // ---------------------------------------------------------------------------

  it('sets projectId to null when selectedProject is empty string', () => {
    const result = buildFeaturesFilters(makeFilterState({ selectedProject: '' }), 0);
    expect(result.projectId).toBeNull();
  });

  it('sets projectId to the given project id when selectedProject is non-empty', () => {
    const result = buildFeaturesFilters(makeFilterState({ selectedProject: 'proj-abc' }), 0);
    expect(result.projectId).toBe('proj-abc');
  });

  it('sets projectId to an arbitrary non-empty project id', () => {
    const result = buildFeaturesFilters(makeFilterState({ selectedProject: 'my-project-123' }), 0);
    expect(result.projectId).toBe('my-project-123');
  });

  // ---------------------------------------------------------------------------
  // search — empty string → null, non-empty → passthrough
  // ---------------------------------------------------------------------------

  it('sets search to null when filterState.search is empty string', () => {
    const result = buildFeaturesFilters(makeFilterState({ search: '' }), 0);
    expect(result.search).toBeNull();
  });

  it('passes through search string when non-empty', () => {
    const result = buildFeaturesFilters(makeFilterState({ search: 'auth feature' }), 0);
    expect(result.search).toBe('auth feature');
  });

  it('passes through a single-character search string', () => {
    const result = buildFeaturesFilters(makeFilterState({ search: 'a' }), 0);
    expect(result.search).toBe('a');
  });

  // ---------------------------------------------------------------------------
  // includeArchived — false → null, true → true
  // ---------------------------------------------------------------------------

  it('sets includeArchived to null when filterState.includeArchived is false', () => {
    const result = buildFeaturesFilters(makeFilterState({ includeArchived: false }), 0);
    expect(result.includeArchived).toBeNull();
  });

  it('sets includeArchived to true when filterState.includeArchived is true', () => {
    const result = buildFeaturesFilters(makeFilterState({ includeArchived: true }), 0);
    expect(result.includeArchived).toBe(true);
  });

  // ---------------------------------------------------------------------------
  // Combined filter scenarios
  // ---------------------------------------------------------------------------

  it('all defaults produce the minimal filter (all nulls, correct pagination)', () => {
    const result = buildFeaturesFilters(makeFilterState(), 0);
    expect(result.status).toBeNull();
    expect(result.projectId).toBeNull();
    expect(result.search).toBeNull();
    expect(result.includeArchived).toBeNull();
    expect(result.limit).toBe(PAGE_SIZE + 1);
    expect(result.offset).toBe(0);
  });

  it('fully specified filters produce correct output on page 3', () => {
    const result = buildFeaturesFilters(
      makeFilterState({
        status: 'failed',
        selectedProject: 'proj-xyz',
        search: 'login',
        includeArchived: true,
      }),
      3
    );
    expect(result.status).toBe('failed');
    expect(result.projectId).toBe('proj-xyz');
    expect(result.search).toBe('login');
    expect(result.includeArchived).toBe(true);
    expect(result.limit).toBe(PAGE_SIZE + 1);
    expect(result.offset).toBe(3 * PAGE_SIZE);
  });

  it('changing the page does not affect filter fields', () => {
    const state = makeFilterState({ status: 'passed', selectedProject: 'proj-1' });
    const page0 = buildFeaturesFilters(state, 0);
    const page2 = buildFeaturesFilters(state, 2);
    expect(page0.status).toBe('passed');
    expect(page2.status).toBe('passed');
    expect(page0.projectId).toBe('proj-1');
    expect(page2.projectId).toBe('proj-1');
  });
});

// =============================================================================
// hasPrevPage
// =============================================================================

describe('hasPrevPage', () => {
  it('returns false for page 0', () => {
    expect(hasPrevPage(0)).toBe(false);
  });

  it('returns true for page 1', () => {
    expect(hasPrevPage(1)).toBe(true);
  });

  it('returns true for page 2', () => {
    expect(hasPrevPage(2)).toBe(true);
  });

  it('returns true for page 10', () => {
    expect(hasPrevPage(10)).toBe(true);
  });

  it('returns true for any page greater than 0', () => {
    for (const page of [1, 2, 3, 5, 100, 1000]) {
      expect(hasPrevPage(page)).toBe(true);
    }
  });

  it('returns a boolean', () => {
    expect(typeof hasPrevPage(0)).toBe('boolean');
    expect(typeof hasPrevPage(1)).toBe('boolean');
  });
});

// =============================================================================
// hasNextPage
// =============================================================================

describe('hasNextPage', () => {
  // ---------------------------------------------------------------------------
  // Sentinel trick: returns true only when resultsLength > pageSize
  // ---------------------------------------------------------------------------

  it('returns false when resultsLength equals PAGE_SIZE (exact page, no next)', () => {
    expect(hasNextPage(PAGE_SIZE, PAGE_SIZE)).toBe(false);
  });

  it('returns true when resultsLength is PAGE_SIZE + 1 (sentinel present)', () => {
    expect(hasNextPage(PAGE_SIZE + 1, PAGE_SIZE)).toBe(true);
  });

  it('returns false when resultsLength is 0', () => {
    expect(hasNextPage(0, PAGE_SIZE)).toBe(false);
  });

  it('returns false when resultsLength is 1 (partial page, no next)', () => {
    expect(hasNextPage(1, PAGE_SIZE)).toBe(false);
  });

  it('returns false when resultsLength equals pageSize (boundary)', () => {
    // Exactly PAGE_SIZE rows returned — no sentinel, no next page
    expect(hasNextPage(25, 25)).toBe(false);
  });

  it('returns true when resultsLength is one more than pageSize (sentinel)', () => {
    expect(hasNextPage(26, 25)).toBe(true);
  });

  it('returns false for any resultsLength <= pageSize', () => {
    for (const len of [0, 1, 10, 24, 25]) {
      expect(hasNextPage(len, PAGE_SIZE)).toBe(false);
    }
  });

  it('returns true for any resultsLength > pageSize', () => {
    for (const len of [26, 27, 50, 100]) {
      expect(hasNextPage(len, PAGE_SIZE)).toBe(true);
    }
  });

  it('works correctly with an arbitrary pageSize argument', () => {
    // pageSize=10: 10 results → false, 11 results → true
    expect(hasNextPage(10, 10)).toBe(false);
    expect(hasNextPage(11, 10)).toBe(true);
  });

  it('returns a boolean', () => {
    expect(typeof hasNextPage(0, PAGE_SIZE)).toBe('boolean');
    expect(typeof hasNextPage(PAGE_SIZE + 1, PAGE_SIZE)).toBe('boolean');
  });
});
