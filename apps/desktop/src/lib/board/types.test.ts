import { describe, it, expect } from 'vitest';
import { BOARD_COLUMN_STATUSES, BOARD_COLUMN_TITLES } from './types.js';
import type { FeatureStatus } from '$lib/backend/types.js';

// ============================================================
// BOARD_COLUMN_STATUSES
// ============================================================

describe('BOARD_COLUMN_STATUSES', () => {
  it('is an array', () => {
    expect(Array.isArray(BOARD_COLUMN_STATUSES)).toBe(true);
  });

  it('contains exactly 5 statuses', () => {
    expect(BOARD_COLUMN_STATUSES).toHaveLength(5);
  });

  it('contains "pending"', () => {
    expect(BOARD_COLUMN_STATUSES).toContain('pending');
  });

  it('contains "in_progress"', () => {
    expect(BOARD_COLUMN_STATUSES).toContain('in_progress');
  });

  it('contains "passed"', () => {
    expect(BOARD_COLUMN_STATUSES).toContain('passed');
  });

  it('contains "failed"', () => {
    expect(BOARD_COLUMN_STATUSES).toContain('failed');
  });

  it('contains "blocked"', () => {
    expect(BOARD_COLUMN_STATUSES).toContain('blocked');
  });

  it('does NOT contain "archived" (archived is not a board column)', () => {
    expect(BOARD_COLUMN_STATUSES).not.toContain('archived');
  });

  it('has no duplicate entries', () => {
    const unique = new Set(BOARD_COLUMN_STATUSES);
    expect(unique.size).toBe(BOARD_COLUMN_STATUSES.length);
  });

  it('maintains a logical board ordering (pending first, blocked last)', () => {
    expect(BOARD_COLUMN_STATUSES[0]).toBe('pending');
    expect(BOARD_COLUMN_STATUSES[BOARD_COLUMN_STATUSES.length - 1]).toBe('blocked');
  });
});

// ============================================================
// BOARD_COLUMN_TITLES
// ============================================================

describe('BOARD_COLUMN_TITLES', () => {
  it('is an object', () => {
    expect(typeof BOARD_COLUMN_TITLES).toBe('object');
    expect(BOARD_COLUMN_TITLES).not.toBeNull();
  });

  it('maps "pending" to a non-empty string', () => {
    expect(typeof BOARD_COLUMN_TITLES.pending).toBe('string');
    expect(BOARD_COLUMN_TITLES.pending.length).toBeGreaterThan(0);
  });

  it('maps "in_progress" to a non-empty string', () => {
    expect(typeof BOARD_COLUMN_TITLES.in_progress).toBe('string');
    expect(BOARD_COLUMN_TITLES.in_progress.length).toBeGreaterThan(0);
  });

  it('maps "passed" to a non-empty string', () => {
    expect(typeof BOARD_COLUMN_TITLES.passed).toBe('string');
    expect(BOARD_COLUMN_TITLES.passed.length).toBeGreaterThan(0);
  });

  it('maps "failed" to a non-empty string', () => {
    expect(typeof BOARD_COLUMN_TITLES.failed).toBe('string');
    expect(BOARD_COLUMN_TITLES.failed.length).toBeGreaterThan(0);
  });

  it('maps "blocked" to a non-empty string', () => {
    expect(typeof BOARD_COLUMN_TITLES.blocked).toBe('string');
    expect(BOARD_COLUMN_TITLES.blocked.length).toBeGreaterThan(0);
  });

  it('maps "archived" to a non-empty string', () => {
    expect(typeof BOARD_COLUMN_TITLES.archived).toBe('string');
    expect(BOARD_COLUMN_TITLES.archived.length).toBeGreaterThan(0);
  });

  it('has the correct title "Pending" for "pending"', () => {
    expect(BOARD_COLUMN_TITLES.pending).toBe('Pending');
  });

  it('has the correct title "In Progress" for "in_progress"', () => {
    expect(BOARD_COLUMN_TITLES.in_progress).toBe('In Progress');
  });

  it('has the correct title "Passed" for "passed"', () => {
    expect(BOARD_COLUMN_TITLES.passed).toBe('Passed');
  });

  it('has the correct title "Failed" for "failed"', () => {
    expect(BOARD_COLUMN_TITLES.failed).toBe('Failed');
  });

  it('has the correct title "Blocked" for "blocked"', () => {
    expect(BOARD_COLUMN_TITLES.blocked).toBe('Blocked');
  });

  it('has the correct title "Archived" for "archived"', () => {
    expect(BOARD_COLUMN_TITLES.archived).toBe('Archived');
  });
});

// ============================================================
// Consistency: BOARD_COLUMN_STATUSES and BOARD_COLUMN_TITLES
// ============================================================

describe('BOARD_COLUMN_STATUSES and BOARD_COLUMN_TITLES consistency', () => {
  it('every status in BOARD_COLUMN_STATUSES has a corresponding title in BOARD_COLUMN_TITLES', () => {
    for (const status of BOARD_COLUMN_STATUSES) {
      expect(BOARD_COLUMN_TITLES[status]).toBeDefined();
      expect(typeof BOARD_COLUMN_TITLES[status]).toBe('string');
    }
  });

  it('all titles for board statuses are human-readable (start with uppercase)', () => {
    for (const status of BOARD_COLUMN_STATUSES) {
      const title = BOARD_COLUMN_TITLES[status];
      expect(title[0]).toBe(title[0].toUpperCase());
    }
  });

  it('no two statuses share the same title', () => {
    const titles = BOARD_COLUMN_STATUSES.map((s) => BOARD_COLUMN_TITLES[s]);
    const unique = new Set(titles);
    expect(unique.size).toBe(titles.length);
  });

  it('BOARD_COLUMN_TITLES covers all FeatureStatus values including "archived"', () => {
    const allStatuses: FeatureStatus[] = [
      'pending',
      'in_progress',
      'passed',
      'failed',
      'blocked',
      'archived',
    ];
    for (const status of allStatuses) {
      expect(BOARD_COLUMN_TITLES[status]).toBeDefined();
    }
  });

  it('BOARD_COLUMN_TITLES has exactly 6 entries (all FeatureStatus variants)', () => {
    expect(Object.keys(BOARD_COLUMN_TITLES)).toHaveLength(6);
  });
});
