import { describe, it, expect } from 'vitest';
import { progressPct, featureStatusVariant, buildFeatureStatsByProject } from './projects-logic.js';
import type { ProjectStats } from './projects-logic.js';
import type { FeatureStatus } from '$lib/backend/types.js';

// =============================================================================
// Helpers
// =============================================================================

function makeStats(overrides: Partial<ProjectStats> = {}): ProjectStats {
  return {
    total: 0,
    passed: 0,
    inProgress: 0,
    failed: 0,
    blocked: 0,
    archived: 0,
    ...overrides,
  };
}

function makeFeature(
  projectId: string,
  status: FeatureStatus
): { _projectId: string; status: FeatureStatus } {
  return { _projectId: projectId, status };
}

// =============================================================================
// progressPct
// =============================================================================

describe('progressPct', () => {
  // ---------------------------------------------------------------------------
  // Zero-total edge cases
  // ---------------------------------------------------------------------------

  it('returns 0 when total is 0 (avoids division by zero via Math.max(...,1))', () => {
    expect(progressPct(makeStats({ total: 0, passed: 0 }))).toBe(0);
  });

  it('returns 0 when all features are archived and passed is 0', () => {
    // total=5, archived=5 → denominator = max(5-5, 1) = 1, passed=0 → 0%
    expect(progressPct(makeStats({ total: 5, archived: 5, passed: 0 }))).toBe(0);
  });

  it('returns 100 when all non-archived features are passed', () => {
    // total=4, archived=1, passed=3 → max(4-1,1)=3, 3/3=100%
    expect(progressPct(makeStats({ total: 4, archived: 1, passed: 3 }))).toBe(100);
  });

  // ---------------------------------------------------------------------------
  // All-passed cases
  // ---------------------------------------------------------------------------

  it('returns 100 when all features are passed (no archived)', () => {
    expect(progressPct(makeStats({ total: 5, passed: 5 }))).toBe(100);
  });

  it('returns 100 when every non-archived feature is passed (multiple archived)', () => {
    // total=10, archived=4, passed=6 → denominator=6, 6/6=100%
    expect(progressPct(makeStats({ total: 10, archived: 4, passed: 6 }))).toBe(100);
  });

  // ---------------------------------------------------------------------------
  // None-passed cases
  // ---------------------------------------------------------------------------

  it('returns 0 when no features are passed (none archived)', () => {
    expect(progressPct(makeStats({ total: 8, passed: 0, inProgress: 8 }))).toBe(0);
  });

  it('returns 0 when no features are passed (some archived)', () => {
    // total=8, archived=2, passed=0 → denominator=6, 0/6=0%
    expect(progressPct(makeStats({ total: 8, archived: 2, passed: 0 }))).toBe(0);
  });

  // ---------------------------------------------------------------------------
  // Mixed / rounding cases
  // ---------------------------------------------------------------------------

  it('returns 50 when half of the non-archived features are passed', () => {
    // total=4, passed=2 → 2/4=50%
    expect(progressPct(makeStats({ total: 4, passed: 2 }))).toBe(50);
  });

  it('rounds to nearest integer (rounds up at .5)', () => {
    // total=3, passed=1 → 1/3 ≈ 33.33 → rounds to 33
    expect(progressPct(makeStats({ total: 3, passed: 1 }))).toBe(33);
  });

  it('rounds 2/3 to 67', () => {
    // total=3, passed=2 → 2/3 ≈ 66.67 → rounds to 67
    expect(progressPct(makeStats({ total: 3, passed: 2 }))).toBe(67);
  });

  it('correctly excludes archived from denominator in a mixed scenario', () => {
    // total=10, archived=2, passed=4, inProgress=2, failed=1, blocked=1
    // denominator = max(10-2, 1) = 8
    // pct = round(4/8 * 100) = 50
    expect(
      progressPct(makeStats({ total: 10, archived: 2, passed: 4, inProgress: 2, failed: 1, blocked: 1 }))
    ).toBe(50);
  });

  it('handles single feature that is passed', () => {
    expect(progressPct(makeStats({ total: 1, passed: 1 }))).toBe(100);
  });

  it('handles single feature that is in_progress', () => {
    expect(progressPct(makeStats({ total: 1, inProgress: 1 }))).toBe(0);
  });

  it('handles single feature that is archived (all archived)', () => {
    // denominator = max(1-1,1) = 1, passed=0 → 0%
    expect(progressPct(makeStats({ total: 1, archived: 1 }))).toBe(0);
  });

  it('returns a value in [0, 100] for arbitrary valid stats', () => {
    const result = progressPct(makeStats({ total: 7, archived: 2, passed: 3, failed: 1, blocked: 1 }));
    expect(result).toBeGreaterThanOrEqual(0);
    expect(result).toBeLessThanOrEqual(100);
  });

  it('returns an integer (Math.round always produces an integer)', () => {
    const result = progressPct(makeStats({ total: 7, passed: 3 }));
    expect(Number.isInteger(result)).toBe(true);
  });

  it('archived-only total=0 should return 0 (denominator clamped to 1)', () => {
    // Degenerate: total=0, archived=0 as well — 0 passed / max(0,1) = 0
    expect(progressPct(makeStats())).toBe(0);
  });
});

// =============================================================================
// featureStatusVariant
// =============================================================================

describe('featureStatusVariant', () => {
  // ---------------------------------------------------------------------------
  // Explicit status mappings
  // ---------------------------------------------------------------------------

  it('"passed" maps to "default"', () => {
    expect(featureStatusVariant('passed')).toBe('default');
  });

  it('"failed" maps to "destructive"', () => {
    expect(featureStatusVariant('failed')).toBe('destructive');
  });

  it('"blocked" maps to "destructive"', () => {
    expect(featureStatusVariant('blocked')).toBe('destructive');
  });

  it('"in_progress" maps to "secondary"', () => {
    expect(featureStatusVariant('in_progress')).toBe('secondary');
  });

  it('"archived" maps to "outline"', () => {
    expect(featureStatusVariant('archived')).toBe('outline');
  });

  // ---------------------------------------------------------------------------
  // Default / unknown cases
  // ---------------------------------------------------------------------------

  it('"pending" maps to "outline" (falls through to default case)', () => {
    expect(featureStatusVariant('pending')).toBe('outline');
  });

  it('unknown string maps to "outline"', () => {
    expect(featureStatusVariant('some_unknown_status')).toBe('outline');
  });

  it('empty string maps to "outline"', () => {
    expect(featureStatusVariant('')).toBe('outline');
  });

  // ---------------------------------------------------------------------------
  // Return-value type invariant
  // ---------------------------------------------------------------------------

  it('always returns one of the four allowed Badge variant strings', () => {
    const allowed = new Set(['default', 'secondary', 'destructive', 'outline']);
    const statuses = ['pending', 'in_progress', 'passed', 'failed', 'blocked', 'archived', ''];
    for (const s of statuses) {
      expect(allowed.has(featureStatusVariant(s))).toBe(true);
    }
  });

  it('failed and blocked share the same "destructive" variant', () => {
    expect(featureStatusVariant('failed')).toBe(featureStatusVariant('blocked'));
  });

  it('passed is the only status that maps to "default"', () => {
    const otherStatuses = ['in_progress', 'failed', 'blocked', 'archived', 'pending'];
    for (const s of otherStatuses) {
      expect(featureStatusVariant(s)).not.toBe('default');
    }
  });

  it('in_progress is the only status that maps to "secondary"', () => {
    const otherStatuses = ['passed', 'failed', 'blocked', 'archived', 'pending'];
    for (const s of otherStatuses) {
      expect(featureStatusVariant(s)).not.toBe('secondary');
    }
  });
});

// =============================================================================
// buildFeatureStatsByProject
// =============================================================================

describe('buildFeatureStatsByProject', () => {
  // ---------------------------------------------------------------------------
  // Empty input
  // ---------------------------------------------------------------------------

  it('returns an empty Map when given an empty array', () => {
    const result = buildFeatureStatsByProject([]);
    expect(result.size).toBe(0);
  });

  // ---------------------------------------------------------------------------
  // Single-project cases
  // ---------------------------------------------------------------------------

  it('creates an entry for a single project', () => {
    const features = [makeFeature('proj-1', 'passed')];
    const result = buildFeatureStatsByProject(features);
    expect(result.has('proj-1')).toBe(true);
  });

  it('counts total correctly for a single project', () => {
    const features = [
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'in_progress'),
      makeFeature('proj-1', 'failed'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.total).toBe(3);
  });

  it('counts "passed" status correctly', () => {
    const features = [
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'failed'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.passed).toBe(2);
  });

  it('counts "in_progress" status correctly', () => {
    const features = [
      makeFeature('proj-1', 'in_progress'),
      makeFeature('proj-1', 'in_progress'),
      makeFeature('proj-1', 'passed'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.inProgress).toBe(2);
  });

  it('counts "failed" status correctly', () => {
    const features = [
      makeFeature('proj-1', 'failed'),
      makeFeature('proj-1', 'passed'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.failed).toBe(1);
  });

  it('counts "blocked" status correctly', () => {
    const features = [
      makeFeature('proj-1', 'blocked'),
      makeFeature('proj-1', 'blocked'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.blocked).toBe(2);
  });

  it('counts "archived" status correctly', () => {
    const features = [
      makeFeature('proj-1', 'archived'),
      makeFeature('proj-1', 'archived'),
      makeFeature('proj-1', 'archived'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.archived).toBe(3);
  });

  it('counts all statuses independently for a single project', () => {
    const features = [
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'in_progress'),
      makeFeature('proj-1', 'failed'),
      makeFeature('proj-1', 'blocked'),
      makeFeature('proj-1', 'archived'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.total).toBe(5);
    expect(stats.passed).toBe(1);
    expect(stats.inProgress).toBe(1);
    expect(stats.failed).toBe(1);
    expect(stats.blocked).toBe(1);
    expect(stats.archived).toBe(1);
  });

  it('zero-initialises all counters for a new project key', () => {
    const features = [makeFeature('proj-1', 'passed')];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.inProgress).toBe(0);
    expect(stats.failed).toBe(0);
    expect(stats.blocked).toBe(0);
    expect(stats.archived).toBe(0);
  });

  // ---------------------------------------------------------------------------
  // Multiple projects
  // ---------------------------------------------------------------------------

  it('creates separate entries for multiple projects', () => {
    const features = [
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-2', 'failed'),
    ];
    const result = buildFeatureStatsByProject(features);
    expect(result.size).toBe(2);
    expect(result.has('proj-1')).toBe(true);
    expect(result.has('proj-2')).toBe(true);
  });

  it('does not mix counts between different projects', () => {
    const features = [
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-2', 'failed'),
      makeFeature('proj-2', 'blocked'),
    ];
    const result = buildFeatureStatsByProject(features);
    const s1 = result.get('proj-1')!;
    const s2 = result.get('proj-2')!;

    expect(s1.total).toBe(2);
    expect(s1.passed).toBe(2);
    expect(s1.failed).toBe(0);

    expect(s2.total).toBe(2);
    expect(s2.failed).toBe(1);
    expect(s2.blocked).toBe(1);
    expect(s2.passed).toBe(0);
  });

  it('correctly handles three projects with mixed statuses', () => {
    const features = [
      makeFeature('alpha', 'passed'),
      makeFeature('alpha', 'in_progress'),
      makeFeature('beta', 'failed'),
      makeFeature('gamma', 'archived'),
      makeFeature('gamma', 'archived'),
      makeFeature('gamma', 'passed'),
    ];
    const result = buildFeatureStatsByProject(features);
    expect(result.size).toBe(3);

    const alpha = result.get('alpha')!;
    expect(alpha.total).toBe(2);
    expect(alpha.passed).toBe(1);
    expect(alpha.inProgress).toBe(1);

    const beta = result.get('beta')!;
    expect(beta.total).toBe(1);
    expect(beta.failed).toBe(1);

    const gamma = result.get('gamma')!;
    expect(gamma.total).toBe(3);
    expect(gamma.archived).toBe(2);
    expect(gamma.passed).toBe(1);
  });

  // ---------------------------------------------------------------------------
  // Unknown / unexpected status values
  // ---------------------------------------------------------------------------

  it('increments total but no named counter for an unknown status', () => {
    // A status not matching any known case should only increment total.
    // Cast to FeatureStatus to simulate a value that slips through at runtime.
    const features = [{ _projectId: 'proj-1', status: 'unknown_status' as FeatureStatus }];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.total).toBe(1);
    expect(stats.passed).toBe(0);
    expect(stats.inProgress).toBe(0);
    expect(stats.failed).toBe(0);
    expect(stats.blocked).toBe(0);
    expect(stats.archived).toBe(0);
  });

  it('handles "pending" status as unknown (not a named bucket)', () => {
    // "pending" is a valid FeatureStatus but is not tallied into a named counter.
    const features = [makeFeature('proj-1', 'pending')];
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(stats.total).toBe(1);
    expect(stats.passed + stats.inProgress + stats.failed + stats.blocked + stats.archived).toBe(0);
  });

  // ---------------------------------------------------------------------------
  // Features with missing / empty project IDs
  // ---------------------------------------------------------------------------

  it('uses empty string as a valid Map key when _projectId is empty string', () => {
    const features = [makeFeature('', 'passed')];
    const result = buildFeatureStatsByProject(features);
    expect(result.has('')).toBe(true);
    expect(result.get('')!.passed).toBe(1);
  });

  it('groups multiple features sharing the same (empty) project id together', () => {
    const features = [
      makeFeature('', 'passed'),
      makeFeature('', 'failed'),
    ];
    const stats = buildFeatureStatsByProject(features).get('')!;
    expect(stats.total).toBe(2);
  });

  // ---------------------------------------------------------------------------
  // Map entry independence
  // ---------------------------------------------------------------------------

  it('returns a new Map on each invocation (does not share state)', () => {
    const features = [makeFeature('proj-1', 'passed')];
    const r1 = buildFeatureStatsByProject(features);
    const r2 = buildFeatureStatsByProject(features);
    // Mutating one should not affect the other
    r1.get('proj-1')!.passed = 999;
    expect(r2.get('proj-1')!.passed).toBe(1);
  });

  // ---------------------------------------------------------------------------
  // Integration: progressPct composed with buildFeatureStatsByProject
  // ---------------------------------------------------------------------------

  it('progressPct(buildFeatureStatsByProject(...).get(id)) gives correct pct', () => {
    const features = [
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'passed'),
      makeFeature('proj-1', 'failed'),
      makeFeature('proj-1', 'archived'),
    ];
    // total=4, archived=1, passed=2 → denominator=3, 2/3 ≈ 67
    const stats = buildFeatureStatsByProject(features).get('proj-1')!;
    expect(progressPct(stats)).toBe(67);
  });

  it('progressPct is 0 for a project with only in_progress features', () => {
    const features = [
      makeFeature('proj-x', 'in_progress'),
      makeFeature('proj-x', 'in_progress'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-x')!;
    expect(progressPct(stats)).toBe(0);
  });

  it('progressPct is 100 for a project with only passed features', () => {
    const features = [
      makeFeature('proj-x', 'passed'),
      makeFeature('proj-x', 'passed'),
      makeFeature('proj-x', 'passed'),
    ];
    const stats = buildFeatureStatsByProject(features).get('proj-x')!;
    expect(progressPct(stats)).toBe(100);
  });

  it('projects not in the features list do not appear in the Map', () => {
    const features = [makeFeature('proj-1', 'passed')];
    const result = buildFeatureStatsByProject(features);
    expect(result.has('proj-2')).toBe(false);
  });
});
