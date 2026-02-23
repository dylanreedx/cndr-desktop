import type {
  AggregatedSession,
  AggregatedFeature,
  AggregatedCommit,
  AggregatedHandoff,
  AggregatedFeatureError,
  AggregatedQualityReflection,
  SessionFilters,
  FeatureFilters,
  CommitFilters,
  HandoffFilters,
  FeatureErrorFilters,
  QualityFilters,
  MemoryFilters,
} from '$lib/backend/types.js';
import type { SessionBlock, TimelineFilterState } from '$lib/board/types.js';
import {
  BOARD_COLUMN_STATUSES,
  BOARD_COLUMN_TITLES,
  type BoardColumn,
} from '../../lib/board/types.js';

// ===================
// Constants
// ===================

export const TIMELINE_SESSIONS_LIMIT = 50;
export const TIMELINE_ITEMS_LIMIT = 500;

// ===================
// safeParseJsonArray
// ===================
// Safely parses a JSON string into a string array. Returns [] on failure or null input.

export function safeParseJsonArray(json: string | null): string[] {
  if (!json) return [];
  try {
    const parsed = JSON.parse(json);
    if (Array.isArray(parsed)) return parsed as string[];
    return [];
  } catch {
    return [];
  }
}

// ===================
// sessionDurationMs
// ===================
// Returns duration in ms (completed_at - started_at) * 1000, or null if either field is missing.

export function sessionDurationMs(session: AggregatedSession): number | null {
  if (session.completed_at == null || session.started_at == null) return null;
  return (session.completed_at - session.started_at) * 1000;
}

// ===================
// buildSessionBlocks
// ===================
// Groups entities under sessions using Map-based O(n+m) indexing.

export function buildSessionBlocks(
  sessions: AggregatedSession[],
  features: AggregatedFeature[],
  commits: AggregatedCommit[],
  handoffs: AggregatedHandoff[],
  errors: AggregatedFeatureError[],
  qualityReflections: AggregatedQualityReflection[]
): SessionBlock[] {
  // Build lookup maps keyed by session_id
  const featuresBySession = new Map<string, AggregatedFeature[]>();
  const commitsBySession = new Map<string, AggregatedCommit[]>();
  const handoffsBySession = new Map<string, AggregatedHandoff[]>();
  const errorsBySession = new Map<string, AggregatedFeatureError[]>();
  const reflectionsBySession = new Map<string, AggregatedQualityReflection[]>();

  for (const feature of features) {
    const sid = feature.session_id;
    if (!sid) continue;
    if (!featuresBySession.has(sid)) featuresBySession.set(sid, []);
    featuresBySession.get(sid)!.push(feature);
  }

  for (const commit of commits) {
    const sid = commit._sessionId;
    if (!commitsBySession.has(sid)) commitsBySession.set(sid, []);
    commitsBySession.get(sid)!.push(commit);
  }

  for (const handoff of handoffs) {
    const sid = handoff._sessionId;
    if (!handoffsBySession.has(sid)) handoffsBySession.set(sid, []);
    handoffsBySession.get(sid)!.push(handoff);
  }

  for (const error of errors) {
    const sid = error._sessionId;
    if (!errorsBySession.has(sid)) errorsBySession.set(sid, []);
    errorsBySession.get(sid)!.push(error);
  }

  for (const reflection of qualityReflections) {
    const sid = reflection._sessionId;
    if (!sid) continue;
    if (!reflectionsBySession.has(sid)) reflectionsBySession.set(sid, []);
    reflectionsBySession.get(sid)!.push(reflection);
  }

  return sessions.map((session) => {
    const sid = session._id;
    const sessionFeatures = featuresBySession.get(sid) ?? [];
    const sessionCommits = commitsBySession.get(sid) ?? [];
    const sessionHandoffs = handoffsBySession.get(sid) ?? [];
    const sessionErrors = errorsBySession.get(sid) ?? [];
    const sessionReflections = reflectionsBySession.get(sid) ?? [];

    return {
      session,
      features: sessionFeatures,
      commits: sessionCommits,
      handoffs: sessionHandoffs,
      errors: sessionErrors,
      qualityReflections: sessionReflections,
      errorCount: sessionErrors.length,
      commitCount: sessionCommits.length,
      hasHandoff: sessionHandoffs.length > 0,
      durationMs: sessionDurationMs(session),
    };
  });
}

// ===================
// sortSessionBlocks
// ===================
// Sort by started_at; nulls float to end regardless of direction.

export function sortSessionBlocks(
  blocks: SessionBlock[],
  direction: 'asc' | 'desc'
): SessionBlock[] {
  return [...blocks].sort((a, b) => {
    const aTime = a.session.started_at;
    const bTime = b.session.started_at;
    if (aTime == null && bTime == null) return 0;
    if (aTime == null) return 1;
    if (bTime == null) return -1;
    return direction === 'asc' ? aTime - bTime : bTime - aTime;
  });
}

// ===================
// buildBoardColumns
// ===================
// Groups features into BoardColumn[] by BOARD_COLUMN_STATUSES, excludes archived.

export function buildBoardColumns(features: AggregatedFeature[]): BoardColumn[] {
  const columnMap = new Map<string, BoardColumn>();
  for (const status of BOARD_COLUMN_STATUSES) {
    columnMap.set(status, {
      status,
      title: BOARD_COLUMN_TITLES[status],
      cards: [],
    });
  }

  for (const feature of features) {
    if (feature.status === 'archived') continue;
    const column = columnMap.get(feature.status);
    if (column) {
      column.cards.push({ id: feature._id, feature });
    }
  }

  return BOARD_COLUMN_STATUSES.map((status) => columnMap.get(status)!);
}

// ===================
// formatDuration
// ===================
// Formats a millisecond duration into human-readable string.

export function formatDuration(ms: number | null): string {
  if (ms == null || ms <= 0) return '';
  const totalSeconds = Math.floor(ms / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;

  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  } else if (minutes > 0) {
    return `${minutes}m`;
  } else {
    return `${seconds}s`;
  }
}

// ===================
// sessionStatusLabel
// ===================

export function sessionStatusLabel(status: string): string {
  switch (status) {
    case 'active':
      return 'Active';
    case 'completed':
      return 'Completed';
    case 'pending':
      return 'Pending';
    default:
      return status;
  }
}

// ===================
// sessionStatusColorClass
// ===================

export function sessionStatusColorClass(status: string): string {
  switch (status) {
    case 'active':
      return 'text-green-500';
    case 'completed':
      return 'text-blue-500';
    case 'pending':
      return 'text-muted-foreground';
    default:
      return 'text-muted-foreground';
  }
}

// ===================
// featureStatusColorClass
// ===================

export function featureStatusColorClass(status: string): string {
  switch (status) {
    case 'passed':
      return 'text-green-500';
    case 'failed':
      return 'text-destructive';
    case 'blocked':
      return 'text-destructive';
    case 'in_progress':
      return 'text-blue-500';
    case 'pending':
      return 'text-muted-foreground';
    case 'archived':
      return 'text-muted-foreground';
    default:
      return 'text-muted-foreground';
  }
}

// ===================
// errorTypeLabel
// ===================

export function errorTypeLabel(errorType: string): string {
  switch (errorType) {
    case 'test_failure':
      return 'Test Failure';
    case 'build_error':
      return 'Build Error';
    case 'runtime_error':
      return 'Runtime Error';
    case 'blocked':
      return 'Blocked';
    case 'other':
      return 'Other';
    default:
      return errorType;
  }
}

// ===================
// buildTimelineFilters
// ===================
// Maps filter state to per-query filter objects.

export interface TimelineQueryFilters {
  sessionsFilters: SessionFilters;
  featuresFilters: FeatureFilters;
  commitsFilters: CommitFilters;
  handoffsFilters: HandoffFilters;
  errorsFilters: FeatureErrorFilters;
  qualityFilters: QualityFilters;
  memoriesFilters: MemoryFilters;
}

export function buildTimelineFilters(state: TimelineFilterState): TimelineQueryFilters {
  const projectId = state.selectedProject || undefined;
  return {
    sessionsFilters: {
      projectId,
      limit: TIMELINE_SESSIONS_LIMIT,
    },
    featuresFilters: {
      projectId,
      includeArchived: false,
      limit: TIMELINE_ITEMS_LIMIT,
    },
    commitsFilters: {
      projectId,
      limit: TIMELINE_ITEMS_LIMIT,
    },
    handoffsFilters: {
      projectId,
      limit: TIMELINE_ITEMS_LIMIT,
    },
    errorsFilters: {
      projectId,
      limit: TIMELINE_ITEMS_LIMIT,
    },
    qualityFilters: {
      projectId,
      limit: TIMELINE_ITEMS_LIMIT,
    },
    memoriesFilters: {
      projectId,
      limit: TIMELINE_ITEMS_LIMIT,
    },
  };
}

// ===================
// countBlockIssues
// ===================
// Counts total issues in a session block: errors + failed/blocked features.

export function countBlockIssues(block: SessionBlock): number {
  const failedOrBlocked = block.features.filter(
    (f) => f.status === 'failed' || f.status === 'blocked'
  ).length;
  return block.errorCount + failedOrBlocked;
}
