import { describe, it, expect } from 'vitest';
import { applyForceLayout } from './graph-layout.js';
import type { GraphNode, GraphEdge } from '$lib/knowledge/graph-data.js';
import type { Memory, MemoryAssociation } from '$lib/backend/types.js';

// =============================================================================
// Fixture Builders
// =============================================================================

function makeMemory(overrides?: Partial<Memory>): Memory {
  return {
    id: 'mem-1',
    project_id: null,
    name: 'Test Memory',
    content: 'content',
    tags: null,
    memory_type: 'general',
    importance: 0.5,
    access_count: 0,
    created_at: 1000,
    last_accessed_at: null,
    ...overrides,
  };
}

function makeAssociation(overrides?: Partial<MemoryAssociation>): MemoryAssociation {
  return {
    id: 'assoc-1',
    source_id: 'mem-1',
    target_id: 'mem-2',
    relation: 'related_to',
    created_at: 1000,
    ...overrides,
  };
}

function makeGraphNode(id: string, x = 0, y = 0): GraphNode {
  return {
    id,
    type: 'default',
    position: { x, y },
    data: {
      label: `Node ${id}`,
      memory: makeMemory({ id }),
      importance: 0.5,
      memoryType: 'general',
    },
  };
}

function makeGraphEdge(id: string, source: string, target: string): GraphEdge {
  return {
    id,
    source,
    target,
    type: 'default',
    data: {
      association: makeAssociation({ id, source_id: source, target_id: target }),
      relationshipType: 'related_to',
    },
  };
}

// =============================================================================
// applyForceLayout
// =============================================================================

describe('applyForceLayout', () => {
  it('returns empty array for empty nodes', () => {
    const result = applyForceLayout([], []);
    expect(result).toEqual([]);
  });

  it('returns empty array for empty nodes even with edges', () => {
    const edge = makeGraphEdge('e1', 'a', 'b');
    const result = applyForceLayout([], [edge]);
    expect(result).toEqual([]);
  });

  it('single node gets a position assigned', () => {
    const node = makeGraphNode('node-1');
    const result = applyForceLayout([node], []);
    expect(result).toHaveLength(1);
    expect(result[0].position).toBeDefined();
    expect(typeof result[0].position.x).toBe('number');
    expect(typeof result[0].position.y).toBe('number');
  });

  it('single node position values are finite numbers', () => {
    const node = makeGraphNode('node-1');
    const result = applyForceLayout([node], []);
    expect(Number.isFinite(result[0].position.x)).toBe(true);
    expect(Number.isFinite(result[0].position.y)).toBe(true);
  });

  it('multiple nodes all get positions assigned', () => {
    const nodes = [makeGraphNode('n1'), makeGraphNode('n2'), makeGraphNode('n3')];
    const result = applyForceLayout(nodes, []);
    expect(result).toHaveLength(3);
    for (const node of result) {
      expect(typeof node.position.x).toBe('number');
      expect(typeof node.position.y).toBe('number');
      expect(Number.isFinite(node.position.x)).toBe(true);
      expect(Number.isFinite(node.position.y)).toBe(true);
    }
  });

  it('multiple nodes get distinct positions (not all at the same point)', () => {
    const nodes = [
      makeGraphNode('n1'),
      makeGraphNode('n2'),
      makeGraphNode('n3'),
      makeGraphNode('n4'),
    ];
    const result = applyForceLayout(nodes, []);
    // With d3-force charge repulsion, nodes should spread out
    const positions = result.map((n) => `${n.position.x.toFixed(2)},${n.position.y.toFixed(2)}`);
    const unique = new Set(positions);
    expect(unique.size).toBeGreaterThan(1);
  });

  it('returns same number of nodes as input', () => {
    const nodes = [makeGraphNode('n1'), makeGraphNode('n2'), makeGraphNode('n3')];
    const result = applyForceLayout(nodes, []);
    expect(result).toHaveLength(nodes.length);
  });

  it('does not mutate input nodes positions', () => {
    const nodes = [makeGraphNode('n1', 0, 0), makeGraphNode('n2', 0, 0)];
    const originalPositions = nodes.map((n) => ({ ...n.position }));
    applyForceLayout(nodes, []);
    for (let i = 0; i < nodes.length; i++) {
      expect(nodes[i].position.x).toBe(originalPositions[i].x);
      expect(nodes[i].position.y).toBe(originalPositions[i].y);
    }
  });

  it('returns new node objects (not the same references)', () => {
    const nodes = [makeGraphNode('n1'), makeGraphNode('n2')];
    const result = applyForceLayout(nodes, []);
    for (let i = 0; i < nodes.length; i++) {
      expect(result[i]).not.toBe(nodes[i]);
    }
  });

  it('preserves all non-position fields on each node', () => {
    const node = makeGraphNode('n1');
    node.data.label = 'Special Label';
    node.data.memoryType = 'pattern';
    const result = applyForceLayout([node], []);
    expect(result[0].id).toBe('n1');
    expect(result[0].data.label).toBe('Special Label');
    expect(result[0].data.memoryType).toBe('pattern');
    expect(result[0].type).toBe('default');
  });

  it('preserves node ids in output', () => {
    const nodes = [makeGraphNode('alpha'), makeGraphNode('beta'), makeGraphNode('gamma')];
    const result = applyForceLayout(nodes, []);
    const ids = result.map((n) => n.id);
    expect(ids).toContain('alpha');
    expect(ids).toContain('beta');
    expect(ids).toContain('gamma');
  });

  it('nodes with edges get positions, not NaN', () => {
    const nodes = [makeGraphNode('n1'), makeGraphNode('n2')];
    const edges = [makeGraphEdge('e1', 'n1', 'n2')];
    const result = applyForceLayout(nodes, edges);
    expect(result).toHaveLength(2);
    for (const node of result) {
      expect(Number.isNaN(node.position.x)).toBe(false);
      expect(Number.isNaN(node.position.y)).toBe(false);
    }
  });

  it('connected nodes via edges get finite positions', () => {
    const nodes = [makeGraphNode('n1'), makeGraphNode('n2'), makeGraphNode('n3')];
    const edges = [
      makeGraphEdge('e1', 'n1', 'n2'),
      makeGraphEdge('e2', 'n2', 'n3'),
    ];
    const result = applyForceLayout(nodes, edges);
    for (const node of result) {
      expect(Number.isFinite(node.position.x)).toBe(true);
      expect(Number.isFinite(node.position.y)).toBe(true);
    }
  });

  it('does not mutate input nodes array reference', () => {
    const nodes = [makeGraphNode('n1'), makeGraphNode('n2')];
    const originalLength = nodes.length;
    applyForceLayout(nodes, []);
    expect(nodes).toHaveLength(originalLength);
  });

  it('result positions differ from the initial (0, 0) starting position for multiple nodes', () => {
    const nodes = [makeGraphNode('n1', 0, 0), makeGraphNode('n2', 0, 0), makeGraphNode('n3', 0, 0)];
    const result = applyForceLayout(nodes, []);
    // After 300 ticks with charge repulsion, at least some nodes should have moved
    const movedCount = result.filter(
      (n) => Math.abs(n.position.x) > 0.01 || Math.abs(n.position.y) > 0.01
    ).length;
    expect(movedCount).toBeGreaterThan(0);
  });
});
