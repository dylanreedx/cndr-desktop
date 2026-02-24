import type {
  ActivityFeedFilters,
  AggregatedFeature,
  AggregatedProject,
  FeatureFilters,
  SessionFilters,
} from '$lib/backend/types.js';
import type { ProjectStats } from './projects-logic.js';

export const PROJECT_DETAIL_FEATURE_LIMIT = 100;
export const PROJECT_DETAIL_SESSIONS_LIMIT = 20;
export const PROJECT_DETAIL_ACTIVITY_LIMIT = 20;

export type ProjectDetailPageState = 'loading' | 'error' | 'not_found' | 'ready';

export interface ProjectDetailPageStateArgs {
  projectsPending: boolean;
  projectsError: boolean;
  projectId: string | null;
  project: Pick<AggregatedProject, '_id'> | null;
}

export interface ProjectDetailFilters {
  features: FeatureFilters;
  sessions: SessionFilters;
  activity: ActivityFeedFilters;
}

export function buildProjectDetailHref(projectId: string): string {
  return `/projects/${encodeURIComponent(projectId)}`;
}

export function decodeProjectRouteId(raw: string | null | undefined): string | null {
  if (!raw) return null;
  try {
    const decoded = decodeURIComponent(raw);
    return decoded.length > 0 ? decoded : null;
  } catch {
    return null;
  }
}

export function findProjectById<T extends Pick<AggregatedProject, '_id'>>(
  projects: T[] | null | undefined,
  projectId: string | null
): T | null {
  if (!projects || !projectId) return null;
  return projects.find((project) => project._id === projectId) ?? null;
}

export function buildProjectDetailFilters(projectId: string): ProjectDetailFilters {
  return {
    features: {
      projectId,
      includeArchived: true,
      limit: PROJECT_DETAIL_FEATURE_LIMIT,
    },
    sessions: {
      projectId,
      limit: PROJECT_DETAIL_SESSIONS_LIMIT,
    },
    activity: {
      projectId,
      limit: PROJECT_DETAIL_ACTIVITY_LIMIT,
    },
  };
}

export function buildProjectFeatureStats(
  features: Pick<AggregatedFeature, 'status'>[]
): ProjectStats {
  const stats: ProjectStats = {
    total: 0,
    passed: 0,
    inProgress: 0,
    failed: 0,
    blocked: 0,
    archived: 0,
  };

  for (const feature of features) {
    stats.total += 1;
    if (feature.status === 'passed') stats.passed += 1;
    else if (feature.status === 'in_progress') stats.inProgress += 1;
    else if (feature.status === 'failed') stats.failed += 1;
    else if (feature.status === 'blocked') stats.blocked += 1;
    else if (feature.status === 'archived') stats.archived += 1;
  }

  return stats;
}

export function buildProjectDetailPageState(args: ProjectDetailPageStateArgs): ProjectDetailPageState {
  if (args.projectsPending) return 'loading';
  if (args.projectsError) return 'error';
  if (!args.projectId || !args.project) return 'not_found';
  return 'ready';
}
