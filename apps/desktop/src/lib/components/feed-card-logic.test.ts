import { describe, it, expect } from 'vitest';
import {
  KIND_META,
  FALLBACK_META,
  getKindMeta,
  getPrimaryText,
  getSecondaryText,
  getTimestamp,
} from './feed-card-logic.js';
import type { ActivityItem } from '$lib/backend/types.js';

// =============================================================================
// Shared fixture builders
// =============================================================================

// Common aggregated-source fields present on every ActivityItem
const SOURCE = {
  _id: 'test-id',
  _sourceDb: '/tmp/test.db',
  _sourceAlias: 'my-project',
};

function makeCommit(overrides: Partial<Parameters<typeof Object.assign>[1]> = {}): ActivityItem {
  return {
    _kind: 'commit',
    ...SOURCE,
    id: 'commit-1',
    feature_id: 'feat-1',
    session_id: 'sess-1',
    commit_hash: 'abc123',
    message: 'Initial commit',
    files_changed: JSON.stringify(['src/main.ts', 'package.json']),
    created_at: 1700000000,
    _featureId: 'feat-1',
    _sessionId: 'sess-1',
    ...overrides,
  } as ActivityItem;
}

function makeHandoff(overrides: Partial<Parameters<typeof Object.assign>[1]> = {}): ActivityItem {
  return {
    _kind: 'handoff',
    ...SOURCE,
    id: 'handoff-1',
    project_id: 'proj-1',
    session_id: 'sess-1',
    current_task: 'Implement login page',
    next_steps: JSON.stringify(['Write tests', 'Deploy to staging']),
    blockers: null,
    files_modified: null,
    git_commit: null,
    created_at: 1700001000,
    _projectId: 'proj-1',
    _sessionId: 'sess-1',
    ...overrides,
  } as ActivityItem;
}

function makeFeatureError(overrides: Partial<Parameters<typeof Object.assign>[1]> = {}): ActivityItem {
  return {
    _kind: 'feature_error',
    ...SOURCE,
    id: 'err-1',
    feature_id: 'feat-1',
    session_id: 'sess-1',
    error: 'Build failed: type mismatch on line 42',
    error_type: 'build_error',
    stack_trace: null,
    attempt_number: 2,
    created_at: 1700002000,
    _featureId: 'feat-1',
    _sessionId: 'sess-1',
    ...overrides,
  } as ActivityItem;
}

function makeQualityReflection(
  overrides: Partial<Parameters<typeof Object.assign>[1]> = {}
): ActivityItem {
  return {
    _kind: 'quality_reflection',
    ...SOURCE,
    id: 'qr-1',
    project_id: 'proj-1',
    feature_id: null,
    session_id: null,
    handoff_id: null,
    reflection_type: 'feature_complete',
    shortcuts_taken: JSON.stringify(['skipped integration tests']),
    tests_skipped: null,
    tests_removed: null,
    known_limitations: null,
    deferred_work: null,
    technical_debt: JSON.stringify(['refactor auth module', 'remove TODO comments']),
    resolved: 0,
    resolved_at: null,
    resolved_notes: null,
    created_at: 1700003000,
    _projectId: 'proj-1',
    ...overrides,
  } as ActivityItem;
}

function makeSession(overrides: Partial<Parameters<typeof Object.assign>[1]> = {}): ActivityItem {
  return {
    _kind: 'session',
    ...SOURCE,
    id: 'sess-1',
    project_id: 'proj-1',
    session_number: 7,
    status: 'active',
    is_initializer: 0,
    started_at: 1700004000,
    completed_at: null,
    progress_notes: 'Working on auth module',
    _projectId: 'proj-1',
    ...overrides,
  } as ActivityItem;
}

function makeFeature(overrides: Partial<Parameters<typeof Object.assign>[1]> = {}): ActivityItem {
  return {
    _kind: 'feature',
    ...SOURCE,
    id: 'feat-1',
    project_id: 'proj-1',
    category: 'auth',
    phase: 3,
    description: 'Add OAuth2 login',
    steps: null,
    depends_on: null,
    status: 'in_progress',
    priority: 1,
    attempt_count: 1,
    last_error: null,
    updated_at: 1700005000,
    session_id: null,
    commit_hash: null,
    archive_reason: null,
    _projectId: 'proj-1',
    ...overrides,
  } as ActivityItem;
}

// =============================================================================
// KIND_META constant
// =============================================================================

describe('KIND_META', () => {
  const expectedKinds = ['commit', 'handoff', 'feature_error', 'quality_reflection', 'session', 'feature'];

  it('has exactly 6 entries', () => {
    expect(Object.keys(KIND_META)).toHaveLength(6);
  });

  it('covers all 6 expected activity kinds', () => {
    for (const kind of expectedKinds) {
      expect(KIND_META[kind]).toBeDefined();
    }
  });

  it('every entry has a non-empty label', () => {
    for (const [, meta] of Object.entries(KIND_META)) {
      expect(typeof meta.label).toBe('string');
      expect(meta.label.length).toBeGreaterThan(0);
    }
  });

  it('every entry has a Tailwind bg- colorClass', () => {
    for (const [, meta] of Object.entries(KIND_META)) {
      expect(meta.colorClass).toMatch(/^bg-/);
    }
  });

  it('all labels are unique', () => {
    const labels = Object.values(KIND_META).map((m) => m.label);
    expect(new Set(labels).size).toBe(labels.length);
  });

  it('all colorClasses are unique', () => {
    const colors = Object.values(KIND_META).map((m) => m.colorClass);
    expect(new Set(colors).size).toBe(colors.length);
  });

  it('commit maps to label "Commit" and "bg-green-500"', () => {
    expect(KIND_META['commit']).toEqual({ label: 'Commit', colorClass: 'bg-green-500' });
  });

  it('handoff maps to label "Handoff" and "bg-blue-500"', () => {
    expect(KIND_META['handoff']).toEqual({ label: 'Handoff', colorClass: 'bg-blue-500' });
  });

  it('feature_error maps to label "Error" and "bg-red-500"', () => {
    expect(KIND_META['feature_error']).toEqual({ label: 'Error', colorClass: 'bg-red-500' });
  });

  it('quality_reflection maps to label "Quality" and "bg-amber-500"', () => {
    expect(KIND_META['quality_reflection']).toEqual({ label: 'Quality', colorClass: 'bg-amber-500' });
  });

  it('session maps to label "Session" and "bg-purple-500"', () => {
    expect(KIND_META['session']).toEqual({ label: 'Session', colorClass: 'bg-purple-500' });
  });

  it('feature maps to label "Feature" and "bg-sky-500"', () => {
    expect(KIND_META['feature']).toEqual({ label: 'Feature', colorClass: 'bg-sky-500' });
  });
});

// =============================================================================
// getKindMeta
// =============================================================================

describe('getKindMeta', () => {
  it('returns correct meta for "commit"', () => {
    expect(getKindMeta('commit')).toEqual({ label: 'Commit', colorClass: 'bg-green-500' });
  });

  it('returns correct meta for "handoff"', () => {
    expect(getKindMeta('handoff')).toEqual({ label: 'Handoff', colorClass: 'bg-blue-500' });
  });

  it('returns correct meta for "feature_error"', () => {
    expect(getKindMeta('feature_error')).toEqual({ label: 'Error', colorClass: 'bg-red-500' });
  });

  it('returns correct meta for "quality_reflection"', () => {
    expect(getKindMeta('quality_reflection')).toEqual({ label: 'Quality', colorClass: 'bg-amber-500' });
  });

  it('returns correct meta for "session"', () => {
    expect(getKindMeta('session')).toEqual({ label: 'Session', colorClass: 'bg-purple-500' });
  });

  it('returns correct meta for "feature"', () => {
    expect(getKindMeta('feature')).toEqual({ label: 'Feature', colorClass: 'bg-sky-500' });
  });

  it('returns kind as label and bg-gray-400 for unknown kind', () => {
    expect(getKindMeta('unknown_kind')).toEqual({ label: 'unknown_kind', colorClass: 'bg-gray-400' });
  });

  it('returns kind as label for empty string kind', () => {
    const result = getKindMeta('');
    expect(result.colorClass).toBe('bg-gray-400');
  });

  it('does not mutate KIND_META when falling back', () => {
    getKindMeta('brand_new_kind');
    expect(KIND_META['brand_new_kind']).toBeUndefined();
  });
});

// =============================================================================
// getPrimaryText
// =============================================================================

describe('getPrimaryText', () => {
  // ---------------------------------------------------------------------------
  // commit
  // ---------------------------------------------------------------------------
  describe('commit', () => {
    it('returns message when message is present', () => {
      const item = makeCommit({ message: 'Fix login bug' });
      expect(getPrimaryText(item)).toBe('Fix login bug');
    });

    it('falls back to commit_hash when message is null', () => {
      const item = makeCommit({ message: null, commit_hash: 'deadbeef' });
      expect(getPrimaryText(item)).toBe('deadbeef');
    });

    it('returns message over commit_hash when both are present', () => {
      const item = makeCommit({ message: 'My message', commit_hash: 'deadbeef' });
      expect(getPrimaryText(item)).toBe('My message');
    });

    it('empty string message returns empty string (not commit_hash)', () => {
      // message ?? commit_hash — empty string is truthy-ish but ?? only guards null/undefined
      const item = makeCommit({ message: '', commit_hash: 'deadbeef' });
      // '' ?? 'deadbeef' is '' because '' is not null/undefined
      expect(getPrimaryText(item)).toBe('');
    });
  });

  // ---------------------------------------------------------------------------
  // handoff
  // ---------------------------------------------------------------------------
  describe('handoff', () => {
    it('returns current_task when present', () => {
      const item = makeHandoff({ current_task: 'Deploy to production' });
      expect(getPrimaryText(item)).toBe('Deploy to production');
    });

    it('falls back to "Session handoff" when current_task is null', () => {
      const item = makeHandoff({ current_task: null });
      expect(getPrimaryText(item)).toBe('Session handoff');
    });
  });

  // ---------------------------------------------------------------------------
  // feature_error
  // ---------------------------------------------------------------------------
  describe('feature_error', () => {
    it('returns the error string', () => {
      const item = makeFeatureError({ error: 'Test suite timed out' });
      expect(getPrimaryText(item)).toBe('Test suite timed out');
    });

    it('returns the full error message verbatim', () => {
      const msg = 'Error: Cannot find module "missing-dep"';
      const item = makeFeatureError({ error: msg });
      expect(getPrimaryText(item)).toBe(msg);
    });
  });

  // ---------------------------------------------------------------------------
  // quality_reflection
  // ---------------------------------------------------------------------------
  describe('quality_reflection', () => {
    it('converts reflection_type underscores to spaces', () => {
      const item = makeQualityReflection({ reflection_type: 'feature_complete' });
      // Only the first underscore is replaced by String.replace (not replaceAll)
      expect(getPrimaryText(item)).toBe('feature complete');
    });

    it('handles single-word reflection_type with no underscore', () => {
      const item = makeQualityReflection({ reflection_type: 'handoff' });
      expect(getPrimaryText(item)).toBe('handoff');
    });

    it('handles "session_complete" reflection type', () => {
      const item = makeQualityReflection({ reflection_type: 'session_complete' });
      expect(getPrimaryText(item)).toBe('session complete');
    });
  });

  // ---------------------------------------------------------------------------
  // session
  // ---------------------------------------------------------------------------
  describe('session', () => {
    it('formats session number and status', () => {
      const item = makeSession({ session_number: 3, status: 'completed' });
      expect(getPrimaryText(item)).toBe('Session #3 \u2014 completed');
    });

    it('includes correct session number for session #1', () => {
      const item = makeSession({ session_number: 1, status: 'pending' });
      expect(getPrimaryText(item)).toBe('Session #1 \u2014 pending');
    });

    it('uses em-dash separator', () => {
      const result = getPrimaryText(makeSession({}));
      expect(result).toContain('\u2014');
    });
  });

  // ---------------------------------------------------------------------------
  // feature
  // ---------------------------------------------------------------------------
  describe('feature', () => {
    it('returns description', () => {
      const item = makeFeature({ description: 'Implement dark mode' });
      expect(getPrimaryText(item)).toBe('Implement dark mode');
    });

    it('returns description verbatim', () => {
      const desc = 'Add OAuth2 login with PKCE flow';
      const item = makeFeature({ description: desc });
      expect(getPrimaryText(item)).toBe(desc);
    });
  });
});

// =============================================================================
// getSecondaryText
// =============================================================================

describe('getSecondaryText', () => {
  // ---------------------------------------------------------------------------
  // commit
  // ---------------------------------------------------------------------------
  describe('commit', () => {
    it('returns "N files changed" for multiple files', () => {
      const item = makeCommit({ files_changed: JSON.stringify(['a.ts', 'b.ts', 'c.ts']) });
      expect(getSecondaryText(item)).toBe('3 files changed');
    });

    it('returns "1 file changed" for exactly one file (singular)', () => {
      const item = makeCommit({ files_changed: JSON.stringify(['only.ts']) });
      expect(getSecondaryText(item)).toBe('1 file changed');
    });

    it('returns empty string when files_changed is null', () => {
      const item = makeCommit({ files_changed: null });
      expect(getSecondaryText(item)).toBe('');
    });

    it('returns empty string for empty files array', () => {
      const item = makeCommit({ files_changed: JSON.stringify([]) });
      expect(getSecondaryText(item)).toBe('');
    });

    it('uses plural "files" for 2 files', () => {
      const item = makeCommit({ files_changed: JSON.stringify(['x.ts', 'y.ts']) });
      expect(getSecondaryText(item)).toContain('files');
    });
  });

  // ---------------------------------------------------------------------------
  // handoff
  // ---------------------------------------------------------------------------
  describe('handoff', () => {
    it('returns "N next steps" for multiple steps', () => {
      const item = makeHandoff({ next_steps: JSON.stringify(['step1', 'step2', 'step3']) });
      expect(getSecondaryText(item)).toBe('3 next steps');
    });

    it('returns "1 next step" for exactly one step (singular)', () => {
      const item = makeHandoff({ next_steps: JSON.stringify(['only step']) });
      expect(getSecondaryText(item)).toBe('1 next step');
    });

    it('returns empty string when next_steps is null', () => {
      const item = makeHandoff({ next_steps: null });
      expect(getSecondaryText(item)).toBe('');
    });

    it('returns empty string for empty steps array', () => {
      const item = makeHandoff({ next_steps: JSON.stringify([]) });
      expect(getSecondaryText(item)).toBe('');
    });
  });

  // ---------------------------------------------------------------------------
  // feature_error
  // ---------------------------------------------------------------------------
  describe('feature_error', () => {
    it('includes error_type with underscores replaced by spaces', () => {
      const item = makeFeatureError({ error_type: 'build_error', attempt_number: 0 });
      // attempt_number 0 is falsy → no attempt suffix
      expect(getSecondaryText(item)).toBe('build error');
    });

    it('appends attempt number when attempt_number is truthy', () => {
      const item = makeFeatureError({ error_type: 'test_failure', attempt_number: 3 });
      expect(getSecondaryText(item)).toBe('test failure \u00b7 attempt 3');
    });

    it('does not append attempt when attempt_number is 0', () => {
      const item = makeFeatureError({ error_type: 'runtime_error', attempt_number: 0 });
      expect(getSecondaryText(item)).toBe('runtime error');
    });

    it('handles "blocked" error_type (no underscore)', () => {
      const item = makeFeatureError({ error_type: 'blocked', attempt_number: 1 });
      expect(getSecondaryText(item)).toBe('blocked \u00b7 attempt 1');
    });

    it('handles "other" error_type (no underscore)', () => {
      const item = makeFeatureError({ error_type: 'other', attempt_number: 0 });
      expect(getSecondaryText(item)).toBe('other');
    });
  });

  // ---------------------------------------------------------------------------
  // quality_reflection
  // ---------------------------------------------------------------------------
  describe('quality_reflection', () => {
    it('returns empty string when no shortcuts and no debt', () => {
      const item = makeQualityReflection({ shortcuts_taken: null, technical_debt: null });
      expect(getSecondaryText(item)).toBe('');
    });

    it('returns shortcut count only when no debt', () => {
      const item = makeQualityReflection({
        shortcuts_taken: JSON.stringify(['skip tests']),
        technical_debt: null,
      });
      expect(getSecondaryText(item)).toBe('1 shortcut');
    });

    it('uses plural "shortcuts" for multiple', () => {
      const item = makeQualityReflection({
        shortcuts_taken: JSON.stringify(['s1', 's2']),
        technical_debt: null,
      });
      expect(getSecondaryText(item)).toBe('2 shortcuts');
    });

    it('returns debt count only when no shortcuts', () => {
      const item = makeQualityReflection({
        shortcuts_taken: null,
        technical_debt: JSON.stringify(['refactor auth']),
      });
      expect(getSecondaryText(item)).toBe('1 debt item');
    });

    it('uses plural "debt items" for multiple debt items', () => {
      const item = makeQualityReflection({
        shortcuts_taken: null,
        technical_debt: JSON.stringify(['d1', 'd2', 'd3']),
      });
      expect(getSecondaryText(item)).toBe('3 debt items');
    });

    it('joins shortcuts and debt with middle-dot separator', () => {
      const item = makeQualityReflection({
        shortcuts_taken: JSON.stringify(['s1', 's2']),
        technical_debt: JSON.stringify(['d1']),
      });
      expect(getSecondaryText(item)).toBe('2 shortcuts \u00b7 1 debt item');
    });

    it('returns empty string for empty arrays', () => {
      const item = makeQualityReflection({
        shortcuts_taken: JSON.stringify([]),
        technical_debt: JSON.stringify([]),
      });
      expect(getSecondaryText(item)).toBe('');
    });
  });

  // ---------------------------------------------------------------------------
  // session
  // ---------------------------------------------------------------------------
  describe('session', () => {
    it('returns progress_notes when present', () => {
      const item = makeSession({ progress_notes: 'Implementing auth module' });
      expect(getSecondaryText(item)).toBe('Implementing auth module');
    });

    it('returns empty string when progress_notes is null', () => {
      const item = makeSession({ progress_notes: null });
      expect(getSecondaryText(item)).toBe('');
    });
  });

  // ---------------------------------------------------------------------------
  // feature
  // ---------------------------------------------------------------------------
  describe('feature', () => {
    it('returns "status · phase N" format', () => {
      const item = makeFeature({ status: 'in_progress', phase: 2 });
      expect(getSecondaryText(item)).toBe('in_progress \u00b7 phase 2');
    });

    it('returns correct format for passed status and phase 0', () => {
      const item = makeFeature({ status: 'passed', phase: 0 });
      expect(getSecondaryText(item)).toBe('passed \u00b7 phase 0');
    });

    it('returns correct format for failed status', () => {
      const item = makeFeature({ status: 'failed', phase: 5 });
      expect(getSecondaryText(item)).toBe('failed \u00b7 phase 5');
    });

    it('includes the middle-dot separator', () => {
      const item = makeFeature({});
      expect(getSecondaryText(item)).toContain('\u00b7');
    });
  });
});

// =============================================================================
// getTimestamp
// =============================================================================

describe('getTimestamp', () => {
  // ---------------------------------------------------------------------------
  // commit
  // ---------------------------------------------------------------------------
  describe('commit', () => {
    it('returns created_at', () => {
      const item = makeCommit({ created_at: 1700000000 });
      expect(getTimestamp(item)).toBe(1700000000);
    });
  });

  // ---------------------------------------------------------------------------
  // handoff
  // ---------------------------------------------------------------------------
  describe('handoff', () => {
    it('returns created_at', () => {
      const item = makeHandoff({ created_at: 1700001000 });
      expect(getTimestamp(item)).toBe(1700001000);
    });
  });

  // ---------------------------------------------------------------------------
  // feature_error
  // ---------------------------------------------------------------------------
  describe('feature_error', () => {
    it('returns created_at', () => {
      const item = makeFeatureError({ created_at: 1700002000 });
      expect(getTimestamp(item)).toBe(1700002000);
    });
  });

  // ---------------------------------------------------------------------------
  // quality_reflection
  // ---------------------------------------------------------------------------
  describe('quality_reflection', () => {
    it('returns created_at', () => {
      const item = makeQualityReflection({ created_at: 1700003000 });
      expect(getTimestamp(item)).toBe(1700003000);
    });
  });

  // ---------------------------------------------------------------------------
  // session
  // ---------------------------------------------------------------------------
  describe('session', () => {
    it('returns started_at when present', () => {
      const item = makeSession({ started_at: 1700004000 });
      expect(getTimestamp(item)).toBe(1700004000);
    });

    it('returns 0 when started_at is null', () => {
      const item = makeSession({ started_at: null });
      expect(getTimestamp(item)).toBe(0);
    });
  });

  // ---------------------------------------------------------------------------
  // feature
  // ---------------------------------------------------------------------------
  describe('feature', () => {
    it('returns updated_at when present', () => {
      const item = makeFeature({ updated_at: 1700005000 });
      expect(getTimestamp(item)).toBe(1700005000);
    });

    it('returns 0 when updated_at is null', () => {
      const item = makeFeature({ updated_at: null });
      expect(getTimestamp(item)).toBe(0);
    });
  });
});

// =============================================================================
// featureStatusVariant — extracted logic from +page.svelte dashboard helper
// =============================================================================

// The pure logic from +page.svelte for badge variants is simple enough to
// inline-test here without a separate module.

function featureStatusVariant(
  status: string
): 'default' | 'secondary' | 'destructive' | 'outline' {
  switch (status) {
    case 'passed':
      return 'default';
    case 'failed':
    case 'blocked':
      return 'destructive';
    case 'in_progress':
      return 'secondary';
    case 'archived':
      return 'outline';
    default:
      return 'outline';
  }
}

describe('featureStatusVariant (dashboard helper)', () => {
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

  it('"pending" maps to "outline" (default case)', () => {
    expect(featureStatusVariant('pending')).toBe('outline');
  });

  it('unknown status maps to "outline"', () => {
    expect(featureStatusVariant('some_unknown_status')).toBe('outline');
  });

  it('returns one of the four allowed Badge variant values for every FeatureStatus', () => {
    const allowed = new Set(['default', 'secondary', 'destructive', 'outline']);
    const statuses = ['pending', 'in_progress', 'passed', 'failed', 'blocked', 'archived'];
    for (const s of statuses) {
      expect(allowed.has(featureStatusVariant(s))).toBe(true);
    }
  });
});

// =============================================================================
// ActivityFeed pagination deduplication logic
// =============================================================================
// The dedup logic in ActivityFeed.svelte is pure enough to unit-test inline.

function deduplicateAndAppend(
  existing: { _id: string }[],
  incoming: { _id: string }[]
): { _id: string }[] {
  const existingIds = new Set(existing.map((i) => i._id));
  const newItems = incoming.filter((i) => !existingIds.has(i._id));
  return [...existing, ...newItems];
}

describe('ActivityFeed dedup+append logic', () => {
  it('appends new items to existing items', () => {
    const existing = [{ _id: 'a' }, { _id: 'b' }];
    const incoming = [{ _id: 'c' }, { _id: 'd' }];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result).toHaveLength(4);
    expect(result.map((i) => i._id)).toEqual(['a', 'b', 'c', 'd']);
  });

  it('filters out duplicates that already exist', () => {
    const existing = [{ _id: 'a' }, { _id: 'b' }];
    const incoming = [{ _id: 'b' }, { _id: 'c' }];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result).toHaveLength(3);
    expect(result.map((i) => i._id)).toEqual(['a', 'b', 'c']);
  });

  it('returns all existing when incoming is fully duplicate', () => {
    const existing = [{ _id: 'a' }, { _id: 'b' }];
    const incoming = [{ _id: 'a' }, { _id: 'b' }];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result).toHaveLength(2);
    expect(result.map((i) => i._id)).toEqual(['a', 'b']);
  });

  it('returns incoming when existing is empty', () => {
    const existing: { _id: string }[] = [];
    const incoming = [{ _id: 'x' }, { _id: 'y' }];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result).toEqual(incoming);
  });

  it('returns existing unchanged when incoming is empty', () => {
    const existing = [{ _id: 'a' }];
    const incoming: { _id: string }[] = [];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result).toEqual(existing);
  });

  it('does not mutate the existing array', () => {
    const existing = [{ _id: 'a' }];
    const incoming = [{ _id: 'b' }];
    const original = [...existing];
    deduplicateAndAppend(existing, incoming);
    expect(existing).toEqual(original);
  });

  it('handles all-new incoming items correctly', () => {
    const existing = [{ _id: '1' }];
    const incoming = [{ _id: '2' }, { _id: '3' }, { _id: '4' }];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result).toHaveLength(4);
  });

  it('preserves order: existing items come before new items', () => {
    const existing = [{ _id: 'old-1' }, { _id: 'old-2' }];
    const incoming = [{ _id: 'new-1' }, { _id: 'old-1' }];
    const result = deduplicateAndAppend(existing, incoming);
    expect(result[0]._id).toBe('old-1');
    expect(result[1]._id).toBe('old-2');
    expect(result[2]._id).toBe('new-1');
  });
});
