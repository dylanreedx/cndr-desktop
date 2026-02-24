import { describe, expect, it } from 'vitest';
import type { FeatureStatus } from '$lib/backend/types.js';
import {
  buildProjectDetailHref,
  buildProjectDetailFilters,
  buildProjectDetailPageState,
  buildProjectFeatureStats,
  decodeProjectRouteId,
  findProjectById,
  PROJECT_DETAIL_ACTIVITY_LIMIT,
  PROJECT_DETAIL_FEATURE_LIMIT,
  PROJECT_DETAIL_SESSIONS_LIMIT,
} from './project-detail-logic.js';

describe('buildProjectDetailHref', () => {
  it('builds a detail href with URL-encoded id', () => {
    expect(buildProjectDetailHref('proj/with spaces')).toBe('/projects/proj%2Fwith%20spaces');
  });
});

describe('decodeProjectRouteId', () => {
  it('decodes encoded ids', () => {
    expect(decodeProjectRouteId('proj%2Fwith%20spaces')).toBe('proj/with spaces');
  });

  it('returns null for malformed encoding', () => {
    expect(decodeProjectRouteId('%E0%A4%A')).toBeNull();
  });

  it('returns null for empty input', () => {
    expect(decodeProjectRouteId('')).toBeNull();
    expect(decodeProjectRouteId(null)).toBeNull();
    expect(decodeProjectRouteId(undefined)).toBeNull();
  });
});

describe('findProjectById', () => {
  const projects = [
    { _id: 'project-1', name: 'One' },
    { _id: 'project/2', name: 'Two' },
  ];

  it('returns the matching project by _id', () => {
    expect(findProjectById(projects, 'project-1')).toEqual(projects[0]);
  });

  it('returns null when no project matches', () => {
    expect(findProjectById(projects, 'missing')).toBeNull();
  });

  it('returns null when id or projects are missing', () => {
    expect(findProjectById(projects, null)).toBeNull();
    expect(findProjectById(null, 'project-1')).toBeNull();
    expect(findProjectById(undefined, 'project-1')).toBeNull();
  });
});

describe('buildProjectDetailFilters', () => {
  it('builds project-scoped filters with expected defaults', () => {
    const filters = buildProjectDetailFilters('proj-abc');
    expect(filters.features).toEqual({
      projectId: 'proj-abc',
      includeArchived: true,
      limit: PROJECT_DETAIL_FEATURE_LIMIT,
    });
    expect(filters.sessions).toEqual({
      projectId: 'proj-abc',
      limit: PROJECT_DETAIL_SESSIONS_LIMIT,
    });
    expect(filters.activity).toEqual({
      projectId: 'proj-abc',
      limit: PROJECT_DETAIL_ACTIVITY_LIMIT,
    });
  });
});

describe('buildProjectFeatureStats', () => {
  function feature(status: FeatureStatus): { status: FeatureStatus } {
    return { status };
  }

  it('counts each supported status and total', () => {
    const stats = buildProjectFeatureStats([
      feature('passed'),
      feature('in_progress'),
      feature('failed'),
      feature('blocked'),
      feature('archived'),
    ]);

    expect(stats).toEqual({
      total: 5,
      passed: 1,
      inProgress: 1,
      failed: 1,
      blocked: 1,
      archived: 1,
    });
  });

  it('counts pending in total only', () => {
    const stats = buildProjectFeatureStats([feature('pending')]);
    expect(stats.total).toBe(1);
    expect(stats.passed).toBe(0);
    expect(stats.inProgress).toBe(0);
    expect(stats.failed).toBe(0);
    expect(stats.blocked).toBe(0);
    expect(stats.archived).toBe(0);
  });
});

describe('buildProjectDetailPageState', () => {
  it('returns loading before any other state', () => {
    expect(
      buildProjectDetailPageState({
        projectsPending: true,
        projectsError: true,
        projectId: null,
        project: null,
      })
    ).toBe('loading');
  });

  it('returns error when projects query fails', () => {
    expect(
      buildProjectDetailPageState({
        projectsPending: false,
        projectsError: true,
        projectId: 'proj-1',
        project: { _id: 'proj-1' },
      })
    ).toBe('error');
  });

  it('returns not_found for unknown or invalid route ids', () => {
    expect(
      buildProjectDetailPageState({
        projectsPending: false,
        projectsError: false,
        projectId: null,
        project: null,
      })
    ).toBe('not_found');

    expect(
      buildProjectDetailPageState({
        projectsPending: false,
        projectsError: false,
        projectId: 'missing',
        project: null,
      })
    ).toBe('not_found');
  });

  it('returns ready when project resolves', () => {
    expect(
      buildProjectDetailPageState({
        projectsPending: false,
        projectsError: false,
        projectId: 'proj-1',
        project: { _id: 'proj-1' },
      })
    ).toBe('ready');
  });
});
