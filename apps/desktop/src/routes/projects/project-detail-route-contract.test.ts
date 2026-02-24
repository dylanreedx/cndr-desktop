import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const listPageSource = readFileSync(new URL('./+page.svelte', import.meta.url), 'utf8');
const detailPageSource = readFileSync(new URL('./[id]/+page.svelte', import.meta.url), 'utf8');

describe('projects list -> detail route contract', () => {
  it('uses project detail href helper on project name links', () => {
    expect(listPageSource).toMatch(/buildProjectDetailHref/);
    expect(listPageSource).toMatch(/href=\{buildProjectDetailHref\(project\._id\)\}/);
  });
});

describe('project detail route state contract', () => {
  it('derives route id decode and page state via project detail helpers', () => {
    expect(detailPageSource).toMatch(/decodeProjectRouteId/);
    expect(detailPageSource).toMatch(/findProjectById/);
    expect(detailPageSource).toMatch(/buildProjectDetailPageState/);
  });

  it('includes loading, error, and not_found page-level branches', () => {
    expect(detailPageSource).toContain("{#if pageState === 'loading'}");
    expect(detailPageSource).toContain("{:else if pageState === 'error'}");
    expect(detailPageSource).toContain("{:else if pageState === 'not_found'}");
    expect(detailPageSource).toContain("{:else if project}");
  });
});

describe('project detail section behavior contract', () => {
  it('features section includes pending, error, empty, and data states', () => {
    expect(detailPageSource).toContain('{#if featuresQuery.isPending}');
    expect(detailPageSource).toContain('{:else if featuresQuery.isError}');
    expect(detailPageSource).toContain('No features yet for this project.');
    expect(detailPageSource).toContain('{#each featuresQuery.data as feature (feature._id)}');
  });

  it('sessions section includes pending, error, empty, and data states', () => {
    expect(detailPageSource).toContain('{#if sessionsQuery.isPending}');
    expect(detailPageSource).toContain('{:else if sessionsQuery.isError}');
    expect(detailPageSource).toContain('No sessions yet for this project.');
    expect(detailPageSource).toContain('{#each sortedSessions as session (session._id)}');
  });

  it('activity section includes pending, error, empty, and load-more behavior', () => {
    expect(detailPageSource).toContain('{#if activityQuery.isPending && activityItems.length === 0}');
    expect(detailPageSource).toContain('{:else if activityQuery.isError && activityItems.length === 0}');
    expect(detailPageSource).toContain('No activity for this project yet.');
    expect(detailPageSource).toContain('{#if activityQuery.isError}');
    expect(detailPageSource).toContain('Could not load more activity: {activityQuery.error}');
    expect(detailPageSource).toContain('{#if activityHasMore}');
    expect(detailPageSource).toContain('onclick={loadMoreActivity}');
    expect(detailPageSource).toContain('disabled={activityQuery.isFetching}');
  });
});

describe('project detail activity cursor contract', () => {
  it('resets activity pagination state when route project id changes', () => {
    expect(detailPageSource).toContain('void queryProjectId;');
    expect(detailPageSource).toContain('activityCursor = null;');
    expect(detailPageSource).toContain('activityItems = [];');
  });
});
