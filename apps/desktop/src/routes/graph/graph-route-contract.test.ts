import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const graphRouteSource = readFileSync(new URL('./+page.svelte', import.meta.url), 'utf8');

describe('graph route state contract', () => {
  it('derives graphViewState through graph logic helpers', () => {
    expect(graphRouteSource).toMatch(/deriveGraphViewState/);
    expect(graphRouteSource).toMatch(/graphViewState = \$derived\(/);
    expect(graphRouteSource).toMatch(/buildGraphData/);
    expect(graphRouteSource).toMatch(/applyForceLayout/);
  });

  it('includes loading, query_error, empty_dataset, empty_filtered, pipeline_error, and ready branches', () => {
    expect(graphRouteSource).toContain("{#if graphViewState === 'loading'}");
    expect(graphRouteSource).toContain("{:else if graphViewState === 'query_error'}");
    expect(graphRouteSource).toContain("{:else if graphViewState === 'empty_dataset'}");
    expect(graphRouteSource).toContain("{:else if graphViewState === 'empty_filtered'}");
    expect(graphRouteSource).toContain("{:else if graphViewState === 'pipeline_error'}");
    expect(graphRouteSource).toContain("{:else if graphViewState === 'ready'}");
  });

  it('renders graph canvas in ready state and keeps fallback branch for unknown states', () => {
    expect(graphRouteSource).toContain('<SvelteFlow');
    expect(graphRouteSource).toContain('<GraphLegend {activeRelations} />');
    expect(graphRouteSource).toContain('Graph status unavailable.');
  });
});
