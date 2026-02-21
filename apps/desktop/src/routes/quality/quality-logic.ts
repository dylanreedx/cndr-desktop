import type { QualityFilters, ReflectionType } from '$lib/backend/types.js';

// ===================
// Constants
// ===================

export const QUALITY_LIMIT = 100;

export const ALL_REFLECTION_TYPES: ReflectionType[] = [
  'feature_complete',
  'session_complete',
  'handoff',
];

export const REFLECTION_TYPE_LABELS: Record<ReflectionType, string> = {
  feature_complete: 'Feature Complete',
  session_complete: 'Session Complete',
  handoff: 'Handoff',
};

export const ISSUE_FIELDS: { key: IssueFieldKey; label: string }[] = [
  { key: 'shortcuts_taken', label: 'Shortcuts Taken' },
  { key: 'tests_skipped', label: 'Tests Skipped' },
  { key: 'tests_removed', label: 'Tests Removed' },
  { key: 'known_limitations', label: 'Known Limitations' },
  { key: 'deferred_work', label: 'Deferred Work' },
  { key: 'technical_debt', label: 'Technical Debt' },
];

// ===================
// Types
// ===================

export type IssueFieldKey =
  | 'shortcuts_taken'
  | 'tests_skipped'
  | 'tests_removed'
  | 'known_limitations'
  | 'deferred_work'
  | 'technical_debt';

export interface IssueFields {
  shortcuts_taken: string | null;
  tests_skipped: string | null;
  tests_removed: string | null;
  known_limitations: string | null;
  deferred_work: string | null;
  technical_debt: string | null;
}

export interface QualityFilterState {
  /** ReflectionType value or '' for "all types" */
  reflectionType: string;
  includeResolved: boolean;
  selectedProject: string;
}

// ===================
// parseJsonArray
// ===================
// Safe JSON parse — returns [] if null, invalid, or not an array.

export function parseJsonArray(json: string | null): string[] {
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
// reflectionTypeLabel
// ===================
// Returns a human-readable label for a reflection type.

export function reflectionTypeLabel(type: string): string {
  return REFLECTION_TYPE_LABELS[type as ReflectionType] ?? type;
}

// ===================
// reflectionTypeBadgeVariant
// ===================
// Returns a shadcn badge variant for a reflection type.

export function reflectionTypeBadgeVariant(
  type: string,
): 'default' | 'secondary' | 'outline' | 'destructive' {
  switch (type as ReflectionType) {
    case 'feature_complete':
      return 'default';
    case 'session_complete':
      return 'secondary';
    case 'handoff':
      return 'outline';
    default:
      return 'outline';
  }
}

// ===================
// countIssues
// ===================
// Sums the total number of items across all 6 JSON array issue fields.

export function countIssues(reflection: IssueFields): number {
  return ISSUE_FIELDS.reduce(
    (total, field) => total + parseJsonArray(reflection[field.key]).length,
    0,
  );
}

// ===================
// buildQualityFilters
// ===================
// Maps a QualityFilterState to a QualityFilters object ready for the query.

export function buildQualityFilters(state: QualityFilterState): QualityFilters {
  return {
    reflectionType: (state.reflectionType as ReflectionType) || null,
    includeResolved: state.includeResolved || null,
    projectId: state.selectedProject || null,
    limit: QUALITY_LIMIT,
  };
}
