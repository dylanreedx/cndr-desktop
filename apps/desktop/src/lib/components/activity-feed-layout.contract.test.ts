import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const activityFeedSource = readFileSync(new URL('./ActivityFeed.svelte', import.meta.url), 'utf8');

describe('activity feed layout contract', () => {
  it('uses full-height column layout with a dedicated scroll container', () => {
    expect(activityFeedSource).toContain('class="flex h-full min-h-0 flex-col"');
    expect(activityFeedSource).toContain('class="min-h-0 flex-1 overflow-y-auto"');
  });

  it('keeps header and load-more footer outside the scrolling body', () => {
    expect(activityFeedSource).toContain('class="shrink-0 border-b px-4 py-3"');
    expect(activityFeedSource).toContain('{#if hasMore && allItems.length > 0}');
    expect(activityFeedSource).toContain('class="shrink-0 border-t px-4 py-3"');
  });
});
