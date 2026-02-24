import { describe, it, expect } from 'vitest';
import {
  TIMELINE_SESSIONS_LIMIT,
  TIMELINE_ITEMS_LIMIT,
  safeParseJsonArray,
  sessionDurationMs,
  buildSessionBlocks,
  sortSessionBlocks,
  buildTimelineSections,
  buildBoardColumns,
  formatDuration,
  sessionStatusLabel,
  sessionStatusColorClass,
  featureStatusColorClass,
  errorTypeLabel,
  buildTimelineFilters,
  countBlockIssues,
} from './timeline-logic.js';
import type { TimelineQueryFilters } from './timeline-logic.js';
import type {
  AggregatedSession,
  AggregatedFeature,
  AggregatedCommit,
  AggregatedHandoff,
  AggregatedFeatureError,
  AggregatedQualityReflection,
} from '$lib/backend/types.js';
import type { SessionBlock } from '$lib/board/types.js';
import { BOARD_COLUMN_STATUSES } from '../../lib/board/types.js';

// =============================================================================
// Fixture Builders
// =============================================================================

function makeSession(overrides?: Partial<AggregatedSession>): AggregatedSession {
  return {
    _id: 'session-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _projectId: 'project-1',
    id: 'session-1',
    project_id: 'project-1',
    session_number: 1,
    status: 'active',
    is_initializer: 0,
    started_at: 1000,
    completed_at: 2000,
    progress_notes: null,
    ...overrides,
  };
}

function makeFeature(overrides?: Partial<AggregatedFeature>): AggregatedFeature {
  return {
    _id: 'feature-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _projectId: 'project-1',
    id: 'feature-1',
    project_id: 'project-1',
    category: 'core',
    phase: 1,
    description: 'A test feature',
    steps: null,
    depends_on: null,
    status: 'pending',
    priority: 1,
    attempt_count: 0,
    last_error: null,
    updated_at: null,
    session_id: 'session-1',
    commit_hash: null,
    archive_reason: null,
    ...overrides,
  };
}

function makeCommit(overrides?: Partial<AggregatedCommit>): AggregatedCommit {
  return {
    _id: 'commit-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _featureId: 'feature-1',
    _sessionId: 'session-1',
    id: 'commit-1',
    feature_id: 'feature-1',
    session_id: 'session-1',
    commit_hash: 'abc123',
    message: 'feat: initial commit',
    files_changed: null,
    created_at: 1500,
    ...overrides,
  };
}

function makeHandoff(overrides?: Partial<AggregatedHandoff>): AggregatedHandoff {
  return {
    _id: 'handoff-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _projectId: 'project-1',
    _sessionId: 'session-1',
    id: 'handoff-1',
    project_id: 'project-1',
    session_id: 'session-1',
    current_task: 'current task',
    next_steps: null,
    blockers: null,
    files_modified: null,
    git_commit: null,
    created_at: 1800,
    ...overrides,
  };
}

function makeError(overrides?: Partial<AggregatedFeatureError>): AggregatedFeatureError {
  return {
    _id: 'error-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _featureId: 'feature-1',
    _sessionId: 'session-1',
    id: 'error-1',
    feature_id: 'feature-1',
    session_id: 'session-1',
    error: 'Something went wrong',
    error_type: 'test_failure',
    stack_trace: null,
    attempt_number: 1,
    created_at: 1600,
    ...overrides,
  };
}

function makeQuality(overrides?: Partial<AggregatedQualityReflection>): AggregatedQualityReflection {
  return {
    _id: 'quality-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _projectId: 'project-1',
    _sessionId: 'session-1',
    id: 'quality-1',
    project_id: 'project-1',
    feature_id: null,
    session_id: 'session-1',
    handoff_id: null,
    reflection_type: 'session_complete',
    shortcuts_taken: null,
    tests_skipped: null,
    tests_removed: null,
    known_limitations: null,
    deferred_work: null,
    technical_debt: null,
    resolved: 0,
    resolved_at: null,
    resolved_notes: null,
    created_at: 1900,
    ...overrides,
  };
}

function makeSessionBlock(overrides?: Partial<SessionBlock>): SessionBlock {
  return {
    session: makeSession(),
    features: [],
    commits: [],
    handoffs: [],
    errors: [],
    qualityReflections: [],
    activityItems: [],
    anchorTimestamp: null,
    errorCount: 0,
    commitCount: 0,
    hasHandoff: false,
    durationMs: 1000000,
    ...overrides,
  };
}

// =============================================================================
// Constants
// =============================================================================

describe('TIMELINE_SESSIONS_LIMIT', () => {
  it('is exactly 50', () => {
    expect(TIMELINE_SESSIONS_LIMIT).toBe(50);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(TIMELINE_SESSIONS_LIMIT)).toBe(true);
    expect(TIMELINE_SESSIONS_LIMIT).toBeGreaterThan(0);
  });
});

describe('TIMELINE_ITEMS_LIMIT', () => {
  it('is exactly 500', () => {
    expect(TIMELINE_ITEMS_LIMIT).toBe(500);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(TIMELINE_ITEMS_LIMIT)).toBe(true);
    expect(TIMELINE_ITEMS_LIMIT).toBeGreaterThan(0);
  });

  it('is greater than TIMELINE_SESSIONS_LIMIT', () => {
    expect(TIMELINE_ITEMS_LIMIT).toBeGreaterThan(TIMELINE_SESSIONS_LIMIT);
  });
});

// =============================================================================
// safeParseJsonArray
// =============================================================================

describe('safeParseJsonArray', () => {
  it('returns [] for null', () => {
    expect(safeParseJsonArray(null)).toEqual([]);
  });

  it('returns [] for empty string', () => {
    expect(safeParseJsonArray('')).toEqual([]);
  });

  it('returns [] for invalid JSON', () => {
    expect(safeParseJsonArray('not valid json')).toEqual([]);
  });

  it('returns [] for partially formed JSON', () => {
    expect(safeParseJsonArray('["a","b"')).toEqual([]);
  });

  it('returns [] for a non-array JSON object', () => {
    expect(safeParseJsonArray('{"key":"value"}')).toEqual([]);
  });

  it('returns [] for a JSON number', () => {
    expect(safeParseJsonArray('42')).toEqual([]);
  });

  it('returns [] for a JSON string scalar', () => {
    expect(safeParseJsonArray('"hello"')).toEqual([]);
  });

  it('returns [] for JSON boolean true', () => {
    expect(safeParseJsonArray('true')).toEqual([]);
  });

  it('returns [] for JSON null', () => {
    expect(safeParseJsonArray('null')).toEqual([]);
  });

  it('parses a valid JSON array of strings', () => {
    expect(safeParseJsonArray('["a","b","c"]')).toEqual(['a', 'b', 'c']);
  });

  it('parses a single-element JSON array', () => {
    expect(safeParseJsonArray('["only"]')).toEqual(['only']);
  });

  it('parses an empty JSON array', () => {
    expect(safeParseJsonArray('[]')).toEqual([]);
  });

  it('parses a multi-element JSON array', () => {
    expect(safeParseJsonArray('["x","y","z"]')).toEqual(['x', 'y', 'z']);
  });

  it('always returns an array', () => {
    for (const input of [null, '', '[]', '["x"]', 'bad', '{}']) {
      expect(Array.isArray(safeParseJsonArray(input))).toBe(true);
    }
  });

  it('returns [] for bare word "undefined"', () => {
    expect(safeParseJsonArray('undefined')).toEqual([]);
  });
});

// =============================================================================
// sessionDurationMs
// =============================================================================

describe('sessionDurationMs', () => {
  it('returns null when started_at is null', () => {
    const session = makeSession({ started_at: null, completed_at: 2000 });
    expect(sessionDurationMs(session)).toBeNull();
  });

  it('returns null when completed_at is null', () => {
    const session = makeSession({ started_at: 1000, completed_at: null });
    expect(sessionDurationMs(session)).toBeNull();
  });

  it('returns null when both are null', () => {
    const session = makeSession({ started_at: null, completed_at: null });
    expect(sessionDurationMs(session)).toBeNull();
  });

  it('returns (completed_at - started_at) * 1000 for valid timestamps', () => {
    const session = makeSession({ started_at: 1000, completed_at: 2000 });
    expect(sessionDurationMs(session)).toBe(1000000);
  });

  it('returns 0 when started_at equals completed_at', () => {
    const session = makeSession({ started_at: 1000, completed_at: 1000 });
    expect(sessionDurationMs(session)).toBe(0);
  });

  it('returns correct value for a 1-second session', () => {
    const session = makeSession({ started_at: 100, completed_at: 101 });
    expect(sessionDurationMs(session)).toBe(1000);
  });

  it('returns correct value for a 1-hour session (3600s)', () => {
    const session = makeSession({ started_at: 0, completed_at: 3600 });
    expect(sessionDurationMs(session)).toBe(3600000);
  });

  it('computes large timestamp differences correctly', () => {
    const session = makeSession({ started_at: 1700000000, completed_at: 1700003600 });
    expect(sessionDurationMs(session)).toBe(3600000);
  });
});

// =============================================================================
// buildSessionBlocks
// =============================================================================

describe('buildSessionBlocks', () => {
  it('returns empty array when sessions is empty', () => {
    const result = buildSessionBlocks([], [], [], [], [], []);
    expect(result).toEqual([]);
  });

  it('creates one block per session', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1' }),
      makeSession({ _id: 'sess-2', id: 'sess-2' }),
      makeSession({ _id: 'sess-3', id: 'sess-3' }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], [], []);
    expect(result).toHaveLength(3);
  });

  it('assigns features to the correct session by session_id', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1' }),
      makeSession({ _id: 'sess-2', id: 'sess-2' }),
    ];
    const features = [
      makeFeature({ _id: 'feat-1', session_id: 'sess-1' }),
      makeFeature({ _id: 'feat-2', session_id: 'sess-2' }),
      makeFeature({ _id: 'feat-3', session_id: 'sess-1' }),
    ];
    const result = buildSessionBlocks(sessions, features, [], [], [], []);
    const block1 = result.find((b) => b.session._id === 'sess-1')!;
    const block2 = result.find((b) => b.session._id === 'sess-2')!;
    expect(block1.features).toHaveLength(2);
    expect(block2.features).toHaveLength(1);
  });

  it('assigns commits to the correct session by _sessionId', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1' }),
      makeSession({ _id: 'sess-2', id: 'sess-2' }),
    ];
    const commits = [
      makeCommit({ _id: 'c-1', _sessionId: 'sess-1' }),
      makeCommit({ _id: 'c-2', _sessionId: 'sess-2' }),
      makeCommit({ _id: 'c-3', _sessionId: 'sess-1' }),
    ];
    const result = buildSessionBlocks(sessions, [], commits, [], [], []);
    const block1 = result.find((b) => b.session._id === 'sess-1')!;
    const block2 = result.find((b) => b.session._id === 'sess-2')!;
    expect(block1.commits).toHaveLength(2);
    expect(block2.commits).toHaveLength(1);
  });

  it('assigns handoffs to the correct session by _sessionId', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1' }),
      makeSession({ _id: 'sess-2', id: 'sess-2' }),
    ];
    const handoffs = [
      makeHandoff({ _id: 'h-1', _sessionId: 'sess-1' }),
      makeHandoff({ _id: 'h-2', _sessionId: 'sess-2' }),
    ];
    const result = buildSessionBlocks(sessions, [], [], handoffs, [], []);
    const block1 = result.find((b) => b.session._id === 'sess-1')!;
    const block2 = result.find((b) => b.session._id === 'sess-2')!;
    expect(block1.handoffs).toHaveLength(1);
    expect(block2.handoffs).toHaveLength(1);
  });

  it('assigns errors to the correct session by _sessionId', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1' }),
      makeSession({ _id: 'sess-2', id: 'sess-2' }),
    ];
    const errors = [
      makeError({ _id: 'e-1', _sessionId: 'sess-1' }),
      makeError({ _id: 'e-2', _sessionId: 'sess-1' }),
      makeError({ _id: 'e-3', _sessionId: 'sess-2' }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], errors, []);
    const block1 = result.find((b) => b.session._id === 'sess-1')!;
    const block2 = result.find((b) => b.session._id === 'sess-2')!;
    expect(block1.errors).toHaveLength(2);
    expect(block2.errors).toHaveLength(1);
  });

  it('assigns quality reflections to the correct session by _sessionId', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1' }),
      makeSession({ _id: 'sess-2', id: 'sess-2' }),
    ];
    const reflections = [
      makeQuality({ _id: 'q-1', _sessionId: 'sess-1' }),
      makeQuality({ _id: 'q-2', _sessionId: 'sess-2' }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], [], reflections);
    const block1 = result.find((b) => b.session._id === 'sess-1')!;
    const block2 = result.find((b) => b.session._id === 'sess-2')!;
    expect(block1.qualityReflections).toHaveLength(1);
    expect(block2.qualityReflections).toHaveLength(1);
  });

  it('computes errorCount correctly', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const errors = [
      makeError({ _id: 'e-1', _sessionId: 'sess-1' }),
      makeError({ _id: 'e-2', _sessionId: 'sess-1' }),
      makeError({ _id: 'e-3', _sessionId: 'sess-1' }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], errors, []);
    expect(result[0].errorCount).toBe(3);
  });

  it('computes commitCount correctly', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const commits = [
      makeCommit({ _id: 'c-1', _sessionId: 'sess-1' }),
      makeCommit({ _id: 'c-2', _sessionId: 'sess-1' }),
    ];
    const result = buildSessionBlocks(sessions, [], commits, [], [], []);
    expect(result[0].commitCount).toBe(2);
  });

  it('sets hasHandoff to true when session has at least one handoff', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const handoffs = [makeHandoff({ _id: 'h-1', _sessionId: 'sess-1' })];
    const result = buildSessionBlocks(sessions, [], [], handoffs, [], []);
    expect(result[0].hasHandoff).toBe(true);
  });

  it('sets hasHandoff to false when session has no handoffs', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const result = buildSessionBlocks(sessions, [], [], [], [], []);
    expect(result[0].hasHandoff).toBe(false);
  });

  it('computes durationMs using sessionDurationMs', () => {
    const sessions = [makeSession({ _id: 'sess-1', started_at: 1000, completed_at: 2000 })];
    const result = buildSessionBlocks(sessions, [], [], [], [], []);
    expect(result[0].durationMs).toBe(1000000);
  });

  it('sets durationMs to null when started_at is null', () => {
    const sessions = [makeSession({ _id: 'sess-1', started_at: null, completed_at: 2000 })];
    const result = buildSessionBlocks(sessions, [], [], [], [], []);
    expect(result[0].durationMs).toBeNull();
  });

  it('session with no children gets empty arrays and zero counts', () => {
    const sessions = [makeSession({ _id: 'sess-orphan', id: 'sess-orphan' })];
    const result = buildSessionBlocks(sessions, [], [], [], [], []);
    const block = result[0];
    expect(block.features).toEqual([]);
    expect(block.commits).toEqual([]);
    expect(block.handoffs).toEqual([]);
    expect(block.errors).toEqual([]);
    expect(block.qualityReflections).toEqual([]);
    expect(block.errorCount).toBe(0);
    expect(block.commitCount).toBe(0);
    expect(block.hasHandoff).toBe(false);
  });

  it('no cross-contamination: entities only appear in their own session block', () => {
    const sessions = [
      makeSession({ _id: 'sess-A', id: 'sess-A' }),
      makeSession({ _id: 'sess-B', id: 'sess-B' }),
    ];
    const features = [makeFeature({ _id: 'feat-A', session_id: 'sess-A' })];
    const commits = [makeCommit({ _id: 'c-B', _sessionId: 'sess-B' })];
    const errors = [makeError({ _id: 'e-A', _sessionId: 'sess-A' })];
    const result = buildSessionBlocks(sessions, features, commits, [], errors, []);
    const blockA = result.find((b) => b.session._id === 'sess-A')!;
    const blockB = result.find((b) => b.session._id === 'sess-B')!;

    expect(blockA.features).toHaveLength(1);
    expect(blockA.commits).toHaveLength(0);
    expect(blockA.errors).toHaveLength(1);

    expect(blockB.features).toHaveLength(0);
    expect(blockB.commits).toHaveLength(1);
    expect(blockB.errors).toHaveLength(0);
  });

  it('skips features with null session_id', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const features = [
      makeFeature({ _id: 'feat-no-session', session_id: null }),
    ];
    const result = buildSessionBlocks(sessions, features, [], [], [], []);
    expect(result[0].features).toHaveLength(0);
  });

  it('skips quality reflections with undefined _sessionId', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const reflections = [
      makeQuality({ _id: 'q-no-session', _sessionId: undefined }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], [], reflections);
    expect(result[0].qualityReflections).toHaveLength(0);
  });

  it('block session reference is the same session object', () => {
    const session = makeSession({ _id: 'sess-1' });
    const result = buildSessionBlocks([session], [], [], [], [], []);
    expect(result[0].session).toBe(session);
  });

  it('builds activityItems in chronological order with _id tie-breaker', () => {
    const sessions = [makeSession({ _id: 'sess-1', id: 'sess-1' })];
    const commits = [
      makeCommit({ _id: 'c-2', _sessionId: 'sess-1', created_at: 20 }),
      makeCommit({ _id: 'c-1', _sessionId: 'sess-1', created_at: 20 }),
    ];
    const handoffs = [makeHandoff({ _id: 'h-1', _sessionId: 'sess-1', created_at: 10 })];
    const result = buildSessionBlocks(sessions, [], commits, handoffs, [], []);

    expect(result[0].activityItems.map((item) => item._id)).toEqual(['h-1', 'c-1', 'c-2']);
  });

  it('uses started_at as anchorTimestamp when available', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1', started_at: 1000, completed_at: 2000 }),
    ];
    const commits = [makeCommit({ _id: 'c-1', _sessionId: 'sess-1', created_at: 3000 })];
    const result = buildSessionBlocks(sessions, [], commits, [], [], []);

    expect(result[0].anchorTimestamp).toBe(1000);
  });

  it('falls back to completed_at when started_at is missing', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1', started_at: null, completed_at: 2000 }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], [], []);

    expect(result[0].anchorTimestamp).toBe(2000);
  });

  it('falls back to latest activity timestamp when session timestamps are missing', () => {
    const sessions = [
      makeSession({ _id: 'sess-1', id: 'sess-1', started_at: null, completed_at: null }),
    ];
    const errors = [
      makeError({ _id: 'e-1', _sessionId: 'sess-1', created_at: 100 }),
      makeError({ _id: 'e-2', _sessionId: 'sess-1', created_at: 300 }),
    ];
    const result = buildSessionBlocks(sessions, [], [], [], errors, []);

    expect(result[0].anchorTimestamp).toBe(300);
  });
});

// =============================================================================
// sortSessionBlocks
// =============================================================================

describe('sortSessionBlocks', () => {
  it('returns empty array for empty input', () => {
    expect(sortSessionBlocks([], 'desc')).toEqual([]);
    expect(sortSessionBlocks([], 'asc')).toEqual([]);
  });

  it('desc puts newer (higher) started_at first', () => {
    const blocks = [
      makeSessionBlock({ session: makeSession({ _id: 's1', started_at: 100 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's2', started_at: 300 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's3', started_at: 200 }) }),
    ];
    const sorted = sortSessionBlocks(blocks, 'desc');
    expect(sorted[0].session._id).toBe('s2');
    expect(sorted[1].session._id).toBe('s3');
    expect(sorted[2].session._id).toBe('s1');
  });

  it('asc puts older (lower) started_at first', () => {
    const blocks = [
      makeSessionBlock({ session: makeSession({ _id: 's1', started_at: 300 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's2', started_at: 100 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's3', started_at: 200 }) }),
    ];
    const sorted = sortSessionBlocks(blocks, 'asc');
    expect(sorted[0].session._id).toBe('s2');
    expect(sorted[1].session._id).toBe('s3');
    expect(sorted[2].session._id).toBe('s1');
  });

  it('nulls float to end in desc direction', () => {
    const blocks = [
      makeSessionBlock({ session: makeSession({ _id: 's-null', started_at: null }) }),
      makeSessionBlock({ session: makeSession({ _id: 's-200', started_at: 200 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's-100', started_at: 100 }) }),
    ];
    const sorted = sortSessionBlocks(blocks, 'desc');
    expect(sorted[sorted.length - 1].session._id).toBe('s-null');
  });

  it('nulls float to end in asc direction', () => {
    const blocks = [
      makeSessionBlock({ session: makeSession({ _id: 's-null', started_at: null }) }),
      makeSessionBlock({ session: makeSession({ _id: 's-200', started_at: 200 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's-100', started_at: 100 }) }),
    ];
    const sorted = sortSessionBlocks(blocks, 'asc');
    expect(sorted[sorted.length - 1].session._id).toBe('s-null');
  });

  it('multiple nulls both float to end in desc', () => {
    const blocks = [
      makeSessionBlock({ session: makeSession({ _id: 'n1', started_at: null }) }),
      makeSessionBlock({ session: makeSession({ _id: 's1', started_at: 100 }) }),
      makeSessionBlock({ session: makeSession({ _id: 'n2', started_at: null }) }),
    ];
    const sorted = sortSessionBlocks(blocks, 'desc');
    expect(sorted[0].session._id).toBe('s1');
    const nullIds = sorted.slice(1).map((b) => b.session._id);
    expect(nullIds).toContain('n1');
    expect(nullIds).toContain('n2');
  });

  it('does not mutate the input array', () => {
    const original = [
      makeSessionBlock({ session: makeSession({ _id: 's1', started_at: 200 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's2', started_at: 100 }) }),
    ];
    const originalOrder = original.map((b) => b.session._id);
    sortSessionBlocks(original, 'desc');
    expect(original.map((b) => b.session._id)).toEqual(originalOrder);
  });

  it('returns a new array (not the same reference)', () => {
    const blocks = [makeSessionBlock()];
    const sorted = sortSessionBlocks(blocks, 'desc');
    expect(sorted).not.toBe(blocks);
  });

  it('single block returns single block in either direction', () => {
    const blocks = [makeSessionBlock({ session: makeSession({ _id: 'only', started_at: 500 }) })];
    expect(sortSessionBlocks(blocks, 'asc')).toHaveLength(1);
    expect(sortSessionBlocks(blocks, 'desc')).toHaveLength(1);
  });

  it('equal timestamps maintain array length', () => {
    const blocks = [
      makeSessionBlock({ session: makeSession({ _id: 's1', started_at: 100 }) }),
      makeSessionBlock({ session: makeSession({ _id: 's2', started_at: 100 }) }),
    ];
    expect(sortSessionBlocks(blocks, 'asc')).toHaveLength(2);
    expect(sortSessionBlocks(blocks, 'desc')).toHaveLength(2);
  });

  it('uses anchorTimestamp over session.started_at when ordering blocks', () => {
    const blocks = [
      makeSessionBlock({
        session: makeSession({ _id: 's1', started_at: 1000 }),
        anchorTimestamp: 100,
      }),
      makeSessionBlock({
        session: makeSession({ _id: 's2', started_at: 200 }),
        anchorTimestamp: 900,
      }),
    ];

    const sorted = sortSessionBlocks(blocks, 'desc');

    expect(sorted.map((block) => block.session._id)).toEqual(['s2', 's1']);
  });
});

// =============================================================================
// buildTimelineSections
// =============================================================================

describe('buildTimelineSections', () => {
  const toEpochSeconds = (isoLocal: string): number =>
    Math.floor(new Date(isoLocal).getTime() / 1000);

  it('groups blocks into Today, Yesterday, date labels, and Unknown Time', () => {
    const now = new Date('2026-02-23T12:00:00');
    const blocks = [
      makeSessionBlock({
        session: makeSession({ _id: 'today', started_at: toEpochSeconds('2026-02-23T09:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-23T09:00:00'),
      }),
      makeSessionBlock({
        session: makeSession({ _id: 'yesterday', started_at: toEpochSeconds('2026-02-22T11:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-22T11:00:00'),
      }),
      makeSessionBlock({
        session: makeSession({ _id: 'older', started_at: toEpochSeconds('2026-02-18T13:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-18T13:00:00'),
      }),
      makeSessionBlock({
        session: makeSession({ _id: 'unknown', started_at: null }),
        anchorTimestamp: null,
      }),
    ];

    const sections = buildTimelineSections(blocks, now);

    expect(sections.map((section) => section.label)).toEqual([
      'Today',
      'Yesterday',
      'Feb 18, 2026',
      'Unknown Time',
    ]);
  });

  it('orders blocks within a section from newest to oldest anchor timestamp', () => {
    const now = new Date('2026-02-23T12:00:00');
    const blocks = [
      makeSessionBlock({
        session: makeSession({ _id: 'b', started_at: toEpochSeconds('2026-02-23T08:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-23T08:00:00'),
      }),
      makeSessionBlock({
        session: makeSession({ _id: 'a', started_at: toEpochSeconds('2026-02-23T09:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-23T09:00:00'),
      }),
    ];

    const sections = buildTimelineSections(blocks, now);

    expect(sections[0].blocks.map((block) => block.session._id)).toEqual(['a', 'b']);
  });

  it('uses session _id as a stable tie-breaker when anchor timestamps match', () => {
    const now = new Date('2026-02-23T12:00:00');
    const blocks = [
      makeSessionBlock({
        session: makeSession({ _id: 'b', started_at: toEpochSeconds('2026-02-23T09:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-23T09:00:00'),
      }),
      makeSessionBlock({
        session: makeSession({ _id: 'a', started_at: toEpochSeconds('2026-02-23T09:00:00') }),
        anchorTimestamp: toEpochSeconds('2026-02-23T09:00:00'),
      }),
    ];

    const sections = buildTimelineSections(blocks, now);

    expect(sections[0].blocks.map((block) => block.session._id)).toEqual(['a', 'b']);
  });

  it('returns empty array when there are no blocks', () => {
    expect(buildTimelineSections([], new Date('2026-02-23T12:00:00'))).toEqual([]);
  });

  it('falls back to session.started_at when anchorTimestamp is null', () => {
    const now = new Date('2026-02-23T12:00:00');
    const blocks = [
      makeSessionBlock({
        session: makeSession({ _id: 'fallback', started_at: toEpochSeconds('2026-02-23T09:00:00') }),
        anchorTimestamp: null,
      }),
    ];

    const sections = buildTimelineSections(blocks, now);

    expect(sections).toHaveLength(1);
    expect(sections[0].label).toBe('Today');
    expect(sections[0].blocks[0].session._id).toBe('fallback');
  });
});

// =============================================================================
// buildBoardColumns
// =============================================================================

describe('buildBoardColumns', () => {
  it('returns columns for all BOARD_COLUMN_STATUSES', () => {
    const result = buildBoardColumns([]);
    expect(result).toHaveLength(BOARD_COLUMN_STATUSES.length);
  });

  it('column statuses match BOARD_COLUMN_STATUSES in order', () => {
    const result = buildBoardColumns([]);
    const statuses = result.map((c) => c.status);
    expect(statuses).toEqual(BOARD_COLUMN_STATUSES);
  });

  it('does not include an archived column', () => {
    const result = buildBoardColumns([]);
    const statuses = result.map((c) => c.status);
    expect(statuses).not.toContain('archived');
  });

  it('columns start with empty cards array when no features given', () => {
    const result = buildBoardColumns([]);
    for (const col of result) {
      expect(col.cards).toEqual([]);
    }
  });

  it('puts a pending feature in the pending column', () => {
    const feature = makeFeature({ _id: 'f1', status: 'pending' });
    const result = buildBoardColumns([feature]);
    const pendingCol = result.find((c) => c.status === 'pending')!;
    expect(pendingCol.cards).toHaveLength(1);
    expect(pendingCol.cards[0].id).toBe('f1');
    expect(pendingCol.cards[0].feature).toBe(feature);
  });

  it('puts an in_progress feature in the in_progress column', () => {
    const feature = makeFeature({ _id: 'f1', status: 'in_progress' });
    const result = buildBoardColumns([feature]);
    const col = result.find((c) => c.status === 'in_progress')!;
    expect(col.cards).toHaveLength(1);
  });

  it('puts a passed feature in the passed column', () => {
    const feature = makeFeature({ _id: 'f1', status: 'passed' });
    const result = buildBoardColumns([feature]);
    const col = result.find((c) => c.status === 'passed')!;
    expect(col.cards).toHaveLength(1);
  });

  it('puts a failed feature in the failed column', () => {
    const feature = makeFeature({ _id: 'f1', status: 'failed' });
    const result = buildBoardColumns([feature]);
    const col = result.find((c) => c.status === 'failed')!;
    expect(col.cards).toHaveLength(1);
  });

  it('puts a blocked feature in the blocked column', () => {
    const feature = makeFeature({ _id: 'f1', status: 'blocked' });
    const result = buildBoardColumns([feature]);
    const col = result.find((c) => c.status === 'blocked')!;
    expect(col.cards).toHaveLength(1);
  });

  it('archived features are excluded from all columns', () => {
    const feature = makeFeature({ _id: 'f1', status: 'archived' });
    const result = buildBoardColumns([feature]);
    for (const col of result) {
      expect(col.cards).toHaveLength(0);
    }
  });

  it('multiple features go to their respective columns', () => {
    const features = [
      makeFeature({ _id: 'f1', status: 'pending' }),
      makeFeature({ _id: 'f2', status: 'pending' }),
      makeFeature({ _id: 'f3', status: 'in_progress' }),
      makeFeature({ _id: 'f4', status: 'passed' }),
    ];
    const result = buildBoardColumns(features);
    expect(result.find((c) => c.status === 'pending')!.cards).toHaveLength(2);
    expect(result.find((c) => c.status === 'in_progress')!.cards).toHaveLength(1);
    expect(result.find((c) => c.status === 'passed')!.cards).toHaveLength(1);
    expect(result.find((c) => c.status === 'failed')!.cards).toHaveLength(0);
    expect(result.find((c) => c.status === 'blocked')!.cards).toHaveLength(0);
  });

  it('each column has a non-empty title', () => {
    const result = buildBoardColumns([]);
    for (const col of result) {
      expect(typeof col.title).toBe('string');
      expect(col.title.length).toBeGreaterThan(0);
    }
  });

  it('card id matches feature _id', () => {
    const feature = makeFeature({ _id: 'feature-xyz', status: 'passed' });
    const result = buildBoardColumns([feature]);
    const card = result.find((c) => c.status === 'passed')!.cards[0];
    expect(card.id).toBe('feature-xyz');
  });
});

// =============================================================================
// formatDuration
// =============================================================================

describe('formatDuration', () => {
  it('returns "" for null', () => {
    expect(formatDuration(null)).toBe('');
  });

  it('returns "" for 0', () => {
    expect(formatDuration(0)).toBe('');
  });

  it('returns "" for negative values', () => {
    expect(formatDuration(-1000)).toBe('');
  });

  it('returns seconds-only format for < 60s (30000ms = 30s)', () => {
    expect(formatDuration(30000)).toBe('30s');
  });

  it('returns "1s" for 1000ms', () => {
    expect(formatDuration(1000)).toBe('1s');
  });

  it('returns "59s" for 59000ms', () => {
    expect(formatDuration(59000)).toBe('59s');
  });

  it('returns minutes-only for exactly 60s (60000ms = 1m)', () => {
    expect(formatDuration(60000)).toBe('1m');
  });

  it('returns minutes format for 45 minutes (2700000ms = 45m)', () => {
    expect(formatDuration(2700000)).toBe('45m');
  });

  it('returns "59m" for 59 minutes', () => {
    expect(formatDuration(59 * 60 * 1000)).toBe('59m');
  });

  it('returns hours and minutes for exactly 1 hour (3600000ms = 1h 0m)', () => {
    expect(formatDuration(3600000)).toBe('1h 0m');
  });

  it('returns hours and minutes for 2h14m', () => {
    const ms = (2 * 3600 + 14 * 60) * 1000;
    expect(formatDuration(ms)).toBe('2h 14m');
  });

  it('returns hours and minutes for 1h 30m', () => {
    const ms = (1 * 3600 + 30 * 60) * 1000;
    expect(formatDuration(ms)).toBe('1h 30m');
  });

  it('always returns a string', () => {
    for (const val of [null, 0, 1000, 60000, 3600000]) {
      expect(typeof formatDuration(val)).toBe('string');
    }
  });

  it('truncates partial seconds (1500ms → 1s)', () => {
    expect(formatDuration(1500)).toBe('1s');
  });
});

// =============================================================================
// sessionStatusLabel
// =============================================================================

describe('sessionStatusLabel', () => {
  it('returns "Active" for "active"', () => {
    expect(sessionStatusLabel('active')).toBe('Active');
  });

  it('returns "Completed" for "completed"', () => {
    expect(sessionStatusLabel('completed')).toBe('Completed');
  });

  it('returns "Pending" for "pending"', () => {
    expect(sessionStatusLabel('pending')).toBe('Pending');
  });

  it('returns the raw value for an unknown status', () => {
    expect(sessionStatusLabel('unknown_status')).toBe('unknown_status');
  });

  it('returns empty string for empty string input', () => {
    expect(sessionStatusLabel('')).toBe('');
  });

  it('returns the raw value for an all-caps unknown status', () => {
    expect(sessionStatusLabel('ACTIVE')).toBe('ACTIVE');
  });

  it('always returns a string', () => {
    for (const status of ['active', 'completed', 'pending', 'other']) {
      expect(typeof sessionStatusLabel(status)).toBe('string');
    }
  });

  it('known statuses produce capitalized labels', () => {
    expect(sessionStatusLabel('active')[0]).toBe('A');
    expect(sessionStatusLabel('completed')[0]).toBe('C');
    expect(sessionStatusLabel('pending')[0]).toBe('P');
  });
});

// =============================================================================
// sessionStatusColorClass
// =============================================================================

describe('sessionStatusColorClass', () => {
  it('returns green class for "active"', () => {
    expect(sessionStatusColorClass('active')).toBe('text-green-500');
  });

  it('returns blue class for "completed"', () => {
    expect(sessionStatusColorClass('completed')).toBe('text-blue-500');
  });

  it('returns muted class for "pending"', () => {
    expect(sessionStatusColorClass('pending')).toBe('text-muted-foreground');
  });

  it('returns fallback muted class for unknown status', () => {
    expect(sessionStatusColorClass('unknown')).toBe('text-muted-foreground');
  });

  it('returns fallback muted class for empty string', () => {
    expect(sessionStatusColorClass('')).toBe('text-muted-foreground');
  });

  it('always returns a non-empty string', () => {
    for (const status of ['active', 'completed', 'pending', 'other', '']) {
      const cls = sessionStatusColorClass(status);
      expect(typeof cls).toBe('string');
      expect(cls.length).toBeGreaterThan(0);
    }
  });

  it('active and completed have different color classes', () => {
    expect(sessionStatusColorClass('active')).not.toBe(sessionStatusColorClass('completed'));
  });
});

// =============================================================================
// featureStatusColorClass
// =============================================================================

describe('featureStatusColorClass', () => {
  it('returns green class for "passed"', () => {
    expect(featureStatusColorClass('passed')).toBe('text-green-500');
  });

  it('returns destructive class for "failed"', () => {
    expect(featureStatusColorClass('failed')).toBe('text-destructive');
  });

  it('returns destructive class for "blocked"', () => {
    expect(featureStatusColorClass('blocked')).toBe('text-destructive');
  });

  it('returns blue class for "in_progress"', () => {
    expect(featureStatusColorClass('in_progress')).toBe('text-blue-500');
  });

  it('returns muted class for "pending"', () => {
    expect(featureStatusColorClass('pending')).toBe('text-muted-foreground');
  });

  it('returns muted class for "archived"', () => {
    expect(featureStatusColorClass('archived')).toBe('text-muted-foreground');
  });

  it('returns muted fallback class for unknown status', () => {
    expect(featureStatusColorClass('unknown')).toBe('text-muted-foreground');
  });

  it('returns muted fallback class for empty string', () => {
    expect(featureStatusColorClass('')).toBe('text-muted-foreground');
  });

  it('passed and failed have different color classes', () => {
    expect(featureStatusColorClass('passed')).not.toBe(featureStatusColorClass('failed'));
  });

  it('failed and blocked share the same destructive color class', () => {
    expect(featureStatusColorClass('failed')).toBe(featureStatusColorClass('blocked'));
  });

  it('always returns a non-empty string', () => {
    for (const status of ['passed', 'failed', 'blocked', 'in_progress', 'pending', 'archived', 'other']) {
      const cls = featureStatusColorClass(status);
      expect(typeof cls).toBe('string');
      expect(cls.length).toBeGreaterThan(0);
    }
  });
});

// =============================================================================
// errorTypeLabel
// =============================================================================

describe('errorTypeLabel', () => {
  it('returns "Test Failure" for "test_failure"', () => {
    expect(errorTypeLabel('test_failure')).toBe('Test Failure');
  });

  it('returns "Build Error" for "build_error"', () => {
    expect(errorTypeLabel('build_error')).toBe('Build Error');
  });

  it('returns "Runtime Error" for "runtime_error"', () => {
    expect(errorTypeLabel('runtime_error')).toBe('Runtime Error');
  });

  it('returns "Blocked" for "blocked"', () => {
    expect(errorTypeLabel('blocked')).toBe('Blocked');
  });

  it('returns "Other" for "other"', () => {
    expect(errorTypeLabel('other')).toBe('Other');
  });

  it('returns the raw string for an unknown error type', () => {
    expect(errorTypeLabel('unknown_error')).toBe('unknown_error');
  });

  it('returns empty string for empty string input', () => {
    expect(errorTypeLabel('')).toBe('');
  });

  it('returns the raw string for an all-caps unknown type', () => {
    expect(errorTypeLabel('TEST_FAILURE')).toBe('TEST_FAILURE');
  });

  it('all known types produce non-empty labels', () => {
    for (const type of ['test_failure', 'build_error', 'runtime_error', 'blocked', 'other']) {
      expect(errorTypeLabel(type).length).toBeGreaterThan(0);
    }
  });

  it('known type labels start with an uppercase letter', () => {
    for (const type of ['test_failure', 'build_error', 'runtime_error', 'blocked', 'other']) {
      const label = errorTypeLabel(type);
      expect(label[0]).toBe(label[0].toUpperCase());
    }
  });

  it('always returns a string', () => {
    for (const type of ['test_failure', 'unknown', '']) {
      expect(typeof errorTypeLabel(type)).toBe('string');
    }
  });
});

// =============================================================================
// buildTimelineFilters
// =============================================================================

describe('buildTimelineFilters', () => {
  it('sets projectId to undefined when selectedProject is empty string', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.sessionsFilters.projectId).toBeUndefined();
    expect(result.featuresFilters.projectId).toBeUndefined();
    expect(result.commitsFilters.projectId).toBeUndefined();
    expect(result.handoffsFilters.projectId).toBeUndefined();
    expect(result.errorsFilters.projectId).toBeUndefined();
    expect(result.qualityFilters.projectId).toBeUndefined();
    expect(result.memoriesFilters.projectId).toBeUndefined();
  });

  it('sets projectId on all filters when selectedProject is non-empty', () => {
    const result = buildTimelineFilters({ selectedProject: 'proj-abc' });
    expect(result.sessionsFilters.projectId).toBe('proj-abc');
    expect(result.featuresFilters.projectId).toBe('proj-abc');
    expect(result.commitsFilters.projectId).toBe('proj-abc');
    expect(result.handoffsFilters.projectId).toBe('proj-abc');
    expect(result.errorsFilters.projectId).toBe('proj-abc');
    expect(result.qualityFilters.projectId).toBe('proj-abc');
    expect(result.memoriesFilters.projectId).toBe('proj-abc');
  });

  it('sessionsFilters limit is TIMELINE_SESSIONS_LIMIT (50)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.sessionsFilters.limit).toBe(TIMELINE_SESSIONS_LIMIT);
  });

  it('featuresFilters limit is TIMELINE_ITEMS_LIMIT (500)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.featuresFilters.limit).toBe(TIMELINE_ITEMS_LIMIT);
  });

  it('commitsFilters limit is TIMELINE_ITEMS_LIMIT (500)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.commitsFilters.limit).toBe(TIMELINE_ITEMS_LIMIT);
  });

  it('handoffsFilters limit is TIMELINE_ITEMS_LIMIT (500)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.handoffsFilters.limit).toBe(TIMELINE_ITEMS_LIMIT);
  });

  it('errorsFilters limit is TIMELINE_ITEMS_LIMIT (500)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.errorsFilters.limit).toBe(TIMELINE_ITEMS_LIMIT);
  });

  it('qualityFilters limit is TIMELINE_ITEMS_LIMIT (500)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.qualityFilters.limit).toBe(TIMELINE_ITEMS_LIMIT);
  });

  it('memoriesFilters limit is TIMELINE_ITEMS_LIMIT (500)', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.memoriesFilters.limit).toBe(TIMELINE_ITEMS_LIMIT);
  });

  it('featuresFilters has includeArchived set to false', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.featuresFilters.includeArchived).toBe(false);
  });

  it('returns an object with all seven filter properties', () => {
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result).toHaveProperty('sessionsFilters');
    expect(result).toHaveProperty('featuresFilters');
    expect(result).toHaveProperty('commitsFilters');
    expect(result).toHaveProperty('handoffsFilters');
    expect(result).toHaveProperty('errorsFilters');
    expect(result).toHaveProperty('qualityFilters');
    expect(result).toHaveProperty('memoriesFilters');
  });

  it('empty string project does not set falsy projectId on sessionsFilters', () => {
    // selectedProject '' maps to undefined (not null or '')
    const result = buildTimelineFilters({ selectedProject: '' });
    expect(result.sessionsFilters.projectId).not.toBe('');
    expect(result.sessionsFilters.projectId).not.toBe(null);
  });

  it('non-empty selectedProject passes through exactly to all filters', () => {
    const result = buildTimelineFilters({ selectedProject: 'my-project-123' });
    expect(result.sessionsFilters.projectId).toBe('my-project-123');
    expect(result.memoriesFilters.projectId).toBe('my-project-123');
  });
});

// =============================================================================
// countBlockIssues
// =============================================================================

describe('countBlockIssues', () => {
  it('returns 0 for a block with no errors and no failed/blocked features', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [makeFeature({ status: 'passed' })],
    });
    expect(countBlockIssues(block)).toBe(0);
  });

  it('returns 0 for a block with empty features and errors', () => {
    const block = makeSessionBlock({ errors: [], errorCount: 0, features: [] });
    expect(countBlockIssues(block)).toBe(0);
  });

  it('counts errors correctly when no failed features', () => {
    const errors = [makeError({ _id: 'e1' }), makeError({ _id: 'e2' }), makeError({ _id: 'e3' })];
    const block = makeSessionBlock({
      errors,
      errorCount: errors.length,
      features: [makeFeature({ status: 'passed' })],
    });
    expect(countBlockIssues(block)).toBe(3);
  });

  it('counts failed features when no errors', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [
        makeFeature({ _id: 'f1', status: 'failed' }),
        makeFeature({ _id: 'f2', status: 'failed' }),
        makeFeature({ _id: 'f3', status: 'passed' }),
      ],
    });
    expect(countBlockIssues(block)).toBe(2);
  });

  it('counts blocked features when no errors', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [
        makeFeature({ _id: 'f1', status: 'blocked' }),
        makeFeature({ _id: 'f2', status: 'in_progress' }),
      ],
    });
    expect(countBlockIssues(block)).toBe(1);
  });

  it('sums errors and failed and blocked features together', () => {
    const errors = [makeError({ _id: 'e1' }), makeError({ _id: 'e2' })];
    const block = makeSessionBlock({
      errors,
      errorCount: errors.length,
      features: [
        makeFeature({ _id: 'f1', status: 'failed' }),
        makeFeature({ _id: 'f2', status: 'blocked' }),
        makeFeature({ _id: 'f3', status: 'passed' }),
      ],
    });
    expect(countBlockIssues(block)).toBe(4);
  });

  it('does not count pending features as issues', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [makeFeature({ status: 'pending' })],
    });
    expect(countBlockIssues(block)).toBe(0);
  });

  it('does not count in_progress features as issues', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [makeFeature({ status: 'in_progress' })],
    });
    expect(countBlockIssues(block)).toBe(0);
  });

  it('does not count archived features as issues', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [makeFeature({ status: 'archived' })],
    });
    expect(countBlockIssues(block)).toBe(0);
  });

  it('uses errorCount (not errors.length) from the block', () => {
    // errorCount is the source of truth, not re-computing from errors array
    const block = makeSessionBlock({
      errors: [],
      errorCount: 5, // manually set high
      features: [],
    });
    expect(countBlockIssues(block)).toBe(5);
  });

  it('always returns a non-negative integer', () => {
    const result = countBlockIssues(makeSessionBlock());
    expect(Number.isInteger(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(0);
  });

  it('counts both failed and blocked features in the same block', () => {
    const block = makeSessionBlock({
      errors: [],
      errorCount: 0,
      features: [
        makeFeature({ _id: 'f1', status: 'failed' }),
        makeFeature({ _id: 'f2', status: 'blocked' }),
        makeFeature({ _id: 'f3', status: 'blocked' }),
      ],
    });
    expect(countBlockIssues(block)).toBe(3);
  });
});
