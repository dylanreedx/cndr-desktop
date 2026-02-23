import {
  forceSimulation,
  forceLink,
  forceManyBody,
  forceCenter,
  forceCollide,
} from 'd3-force';
import type { GraphNode, GraphEdge } from '$lib/knowledge/graph-data.js';

// ===================
// applyForceLayout
// ===================
// Runs a d3-force simulation synchronously (300 ticks) and returns new nodes with
// updated positions. Does NOT mutate the input arrays.

export function applyForceLayout(nodes: GraphNode[], edges: GraphEdge[]): GraphNode[] {
  if (nodes.length === 0) return [];

  // Create mutable copies for d3 simulation (d3 mutates its node objects)
  const simNodes = nodes.map((n) => ({
    id: n.id,
    x: n.position.x || 0,
    y: n.position.y || 0,
  }));

  // d3-force link needs objects with source/target matching node ids
  const simLinks = edges.map((e) => ({
    source: e.source,
    target: e.target,
  }));

  const simulation = forceSimulation(simNodes)
    .force(
      'link',
      forceLink(simLinks)
        .id((d: any) => d.id)
        .distance(120)
    )
    .force('charge', forceManyBody().strength(-200))
    .force('center', forceCenter(0, 0))
    .force('collide', forceCollide(60))
    .stop();

  // Run synchronously to convergence
  simulation.tick(300);

  // Map computed positions back to new GraphNode objects (no mutation of input)
  const positionById = new Map(simNodes.map((n) => [n.id, { x: n.x, y: n.y }]));

  return nodes.map((n) => {
    const pos = positionById.get(n.id);
    return {
      ...n,
      position: pos ?? n.position,
    };
  });
}
