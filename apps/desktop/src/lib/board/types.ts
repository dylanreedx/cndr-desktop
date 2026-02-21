import type { FeatureStatus, AggregatedFeature } from '$lib/backend/types.js';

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
