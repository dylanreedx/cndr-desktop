import type {
  FeatureStatus,
  AggregatedFeature,
  AggregatedSession,
  AggregatedCommit,
  AggregatedHandoff,
  AggregatedFeatureError,
  AggregatedQualityReflection,
} from '$lib/backend/types.js';

export interface BoardCard {
  id: string;
  feature: AggregatedFeature;
}

export interface BoardColumn {
  status: FeatureStatus;
  title: string;
  cards: BoardCard[];
}

export const BOARD_COLUMN_STATUSES: FeatureStatus[] = [
  'pending',
  'in_progress',
  'passed',
  'failed',
  'blocked'
];

export const BOARD_COLUMN_TITLES: Record<FeatureStatus, string> = {
  pending: 'Pending',
  in_progress: 'In Progress',
  passed: 'Passed',
  failed: 'Failed',
  blocked: 'Blocked',
  archived: 'Archived'
};

// ===================
// Timeline types
// ===================

export type TimelineViewMode = 'timeline' | 'board';

export interface TimelineFilterState {
  selectedProject: string;
}

export interface SessionBlock {
  session: AggregatedSession;
  features: AggregatedFeature[];
  commits: AggregatedCommit[];
  handoffs: AggregatedHandoff[];
  errors: AggregatedFeatureError[];
  qualityReflections: AggregatedQualityReflection[];
  activityItems: SessionActivityItem[];
  anchorTimestamp: number | null;
  errorCount: number;
  commitCount: number;
  hasHandoff: boolean;
  durationMs: number | null;
}

export type SessionActivityItem =
  | ({ _kind: 'commit' } & AggregatedCommit)
  | ({ _kind: 'handoff' } & AggregatedHandoff)
  | ({ _kind: 'feature_error' } & AggregatedFeatureError)
  | ({ _kind: 'quality_reflection' } & AggregatedQualityReflection);

export interface TimelineSection {
  key: string;
  label: string;
  blocks: SessionBlock[];
}
