import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const dashboardSource = readFileSync(new URL('./+page.svelte', import.meta.url), 'utf8');

describe('dashboard activity layout contract', () => {
  it('uses desktop grid alignment classes to avoid stretched activity column', () => {
    expect(dashboardSource).toContain('grid gap-6 lg:grid-cols-[1fr_320px] lg:items-start');
    expect(dashboardSource).toContain('class="shrink-0 lg:self-start"');
  });

  it('bounds activity card height on desktop while keeping mobile natural flow', () => {
    expect(dashboardSource).toContain('lg:h-[calc(100vh-8rem)]');
    expect(dashboardSource).toContain('overflow-hidden rounded-xl border bg-card');
    expect(dashboardSource).toContain('<ActivityFeed />');
  });
});
