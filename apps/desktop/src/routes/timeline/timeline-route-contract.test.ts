import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const timelineRouteSource = readFileSync(new URL('./+page.svelte', import.meta.url), 'utf8');

describe('timeline route contract', () => {
  it('defaults view mode to timeline', () => {
    expect(timelineRouteSource).toMatch(/let viewMode = \$state<TimelineViewMode>\('timeline'\);/);
  });

  it('allows explicit timeline and board mode toggles', () => {
    expect(timelineRouteSource).toContain("onclick={() => { viewMode = 'timeline'; }}");
    expect(timelineRouteSource).toContain("onclick={() => { viewMode = 'board'; }}");
    expect(timelineRouteSource).toContain("variant={viewMode === 'timeline' ? 'default' : 'ghost'}");
    expect(timelineRouteSource).toContain("variant={viewMode === 'board' ? 'default' : 'ghost'}");
  });

  it('uses explicit loading, error, empty timeline, board, and timeline-list branches', () => {
    expect(timelineRouteSource).toContain('{#if isLoading}');
    expect(timelineRouteSource).toContain('{:else if hasError}');
    expect(timelineRouteSource).toContain("{:else if viewMode === 'timeline' && timelineSections.length === 0}");
    expect(timelineRouteSource).toContain("{:else if viewMode === 'board'}");
    expect(timelineRouteSource).toContain('<SessionBoardView columns={boardColumns} />');
    expect(timelineRouteSource).toContain('<SessionListView sections={timelineSections} {memories} />');
  });
});
