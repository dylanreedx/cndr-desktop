import { describe, it, expect } from 'vitest';
import { buildGraphData } from './graph-data.js';
import type { Memory, MemoryAssociation } from '$lib/backend/types.js';

// ============================================================
// Helpers: minimal Memory / MemoryAssociation factories
// ============================================================

function makeMemory(overrides: Partial<Memory> & { id: string; name: string }): Memory {
  return {
    id: overrides.id,
    project_id: overrides.project_id ?? null,
    name: overrides.name,
    content: overrides.content ?? 'content',
    tags: overrides.tags ?? null,
    memory_type: overrides.memory_type ?? 'general',
    importance: overrides.importance ?? 0.5,
    access_count: overrides.access_count ?? 0,
    created_at: overrides.created_at ?? 1000,
    last_accessed_at: overrides.last_accessed_at ?? null,
  };
}

function makeAssociation(
  overrides: Partial<MemoryAssociation> & { id: string; source_id: string; target_id: string }
): MemoryAssociation {
  return {
    id: overrides.id,
    source_id: overrides.source_id,
    target_id: overrides.target_id,
    relation: overrides.relation ?? 'related_to',
    created_at: overrides.created_at ?? 2000,
  };
}

// ============================================================
// Empty inputs
// ============================================================

describe('buildGraphData – empty inputs', () => {
  it('returns empty nodes and edges for empty memories and associations', () => {
    const result = buildGraphData([], []);
    expect(result.nodes).toEqual([]);
    expect(result.edges).toEqual([]);
  });

  it('returns empty edges when associations list is empty but memories exist', () => {
    const memories = [makeMemory({ id: 'mem-1', name: 'Alpha' })];
    const result = buildGraphData(memories, []);
    expect(result.edges).toEqual([]);
    expect(result.nodes).toHaveLength(1);
  });

  it('returns empty nodes when memories list is empty even with associations', () => {
    const assoc = makeAssociation({ id: 'a1', source_id: 'mem-1', target_id: 'mem-2' });
    const result = buildGraphData([], [assoc]);
    expect(result.nodes).toEqual([]);
    expect(result.edges).toEqual([]);
  });
});

// ============================================================
// Single memory, no associations
// ============================================================

describe('buildGraphData – single memory', () => {
  const mem = makeMemory({ id: 'mem-1', name: 'Pattern: use vitest', importance: 0.7, memory_type: 'pattern' });

  it('produces exactly one node', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes).toHaveLength(1);
  });

  it('node id equals memory id', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].id).toBe('mem-1');
  });

  it('node type is "default"', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].type).toBe('default');
  });

  it('node position is { x: 0, y: 0 }', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].position).toEqual({ x: 0, y: 0 });
  });

  it('node data.label equals memory name', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].data.label).toBe('Pattern: use vitest');
  });

  it('node data.memory is the original Memory object', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].data.memory).toBe(mem);
  });

  it('node data.importance equals memory.importance', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].data.importance).toBe(0.7);
  });

  it('node data.memoryType equals memory.memory_type', () => {
    const { nodes } = buildGraphData([mem], []);
    expect(nodes[0].data.memoryType).toBe('pattern');
  });
});

// ============================================================
// Multiple memories with associations
// ============================================================

describe('buildGraphData – multiple memories with associations', () => {
  const memA = makeMemory({ id: 'mem-a', name: 'Alpha', importance: 0.2, memory_type: 'general' });
  const memB = makeMemory({ id: 'mem-b', name: 'Beta', importance: 0.6, memory_type: 'decision' });
  const memC = makeMemory({ id: 'mem-c', name: 'Gamma', importance: 0.9, memory_type: 'gotcha' });

  const assocAB = makeAssociation({ id: 'a1', source_id: 'mem-a', target_id: 'mem-b', relation: 'updates' });
  const assocBC = makeAssociation({ id: 'a2', source_id: 'mem-b', target_id: 'mem-c', relation: 'related_to' });
  const assocAC = makeAssociation({ id: 'a3', source_id: 'mem-a', target_id: 'mem-c', relation: 'contradicts' });

  it('produces three nodes for three memories', () => {
    const { nodes } = buildGraphData([memA, memB, memC], [assocAB]);
    expect(nodes).toHaveLength(3);
  });

  it('node ids match memory ids in order', () => {
    const { nodes } = buildGraphData([memA, memB, memC], []);
    expect(nodes.map((n) => n.id)).toEqual(['mem-a', 'mem-b', 'mem-c']);
  });

  it('produces correct number of edges when all associations are present', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocAB, assocBC, assocAC]);
    expect(edges).toHaveLength(3);
  });

  it('edge id is prefixed with "e-" followed by association id', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocAB]);
    expect(edges[0].id).toBe('e-a1');
  });

  it('edge source and target match association source_id and target_id', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocAB]);
    expect(edges[0].source).toBe('mem-a');
    expect(edges[0].target).toBe('mem-b');
  });

  it('edge type is "default"', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocBC]);
    expect(edges[0].type).toBe('default');
  });

  it('edge data.association is the original MemoryAssociation object', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocAB]);
    expect(edges[0].data.association).toBe(assocAB);
  });

  it('edge data.relationshipType equals association.relation', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocAB]);
    expect(edges[0].data.relationshipType).toBe('updates');
  });

  it('correctly maps all three relation types', () => {
    const { edges } = buildGraphData([memA, memB, memC], [assocAB, assocBC, assocAC]);
    const relationTypes = edges.map((e) => e.data.relationshipType);
    expect(relationTypes).toContain('updates');
    expect(relationTypes).toContain('related_to');
    expect(relationTypes).toContain('contradicts');
  });
});

// ============================================================
// Filtering: associations with missing nodes are excluded
// ============================================================

describe('buildGraphData – filtering associations with missing nodes', () => {
  const memA = makeMemory({ id: 'mem-a', name: 'Alpha' });
  const memB = makeMemory({ id: 'mem-b', name: 'Beta' });

  it('excludes association where source_id is not in memories', () => {
    const orphanSource = makeAssociation({ id: 'a-orphan', source_id: 'missing-x', target_id: 'mem-a' });
    const { edges } = buildGraphData([memA, memB], [orphanSource]);
    expect(edges).toHaveLength(0);
  });

  it('excludes association where target_id is not in memories', () => {
    const orphanTarget = makeAssociation({ id: 'a-orphan', source_id: 'mem-a', target_id: 'missing-y' });
    const { edges } = buildGraphData([memA, memB], [orphanTarget]);
    expect(edges).toHaveLength(0);
  });

  it('excludes association where both source and target are missing', () => {
    const bothMissing = makeAssociation({ id: 'a-orphan', source_id: 'ghost-1', target_id: 'ghost-2' });
    const { edges } = buildGraphData([memA, memB], [bothMissing]);
    expect(edges).toHaveLength(0);
  });

  it('includes valid associations and excludes invalid ones in the same call', () => {
    const validAssoc = makeAssociation({ id: 'a-valid', source_id: 'mem-a', target_id: 'mem-b' });
    const invalidAssoc = makeAssociation({ id: 'a-invalid', source_id: 'mem-a', target_id: 'ghost-z' });
    const { edges } = buildGraphData([memA, memB], [validAssoc, invalidAssoc]);
    expect(edges).toHaveLength(1);
    expect(edges[0].id).toBe('e-a-valid');
  });

  it('does not add phantom nodes even when orphan associations exist', () => {
    const orphan = makeAssociation({ id: 'a-ghost', source_id: 'ghost', target_id: 'mem-a' });
    const { nodes } = buildGraphData([memA], [orphan]);
    expect(nodes).toHaveLength(1);
    expect(nodes[0].id).toBe('mem-a');
  });
});

// ============================================================
// Node count always equals memories.length (no deduplication expected)
// ============================================================

describe('buildGraphData – node count invariants', () => {
  it('node count equals memories.length for 0 memories', () => {
    expect(buildGraphData([], []).nodes).toHaveLength(0);
  });

  it('node count equals memories.length for 1 memory', () => {
    const m = makeMemory({ id: 'm1', name: 'One' });
    expect(buildGraphData([m], []).nodes).toHaveLength(1);
  });

  it('node count equals memories.length for 5 memories', () => {
    const memories = Array.from({ length: 5 }, (_, i) =>
      makeMemory({ id: `m-${i}`, name: `Memory ${i}` })
    );
    expect(buildGraphData(memories, []).nodes).toHaveLength(5);
  });
});

// ============================================================
// Diagnostics
// ============================================================

describe('buildGraphData – diagnostics', () => {
  it('returns zeroed diagnostics for empty input', () => {
    const result = buildGraphData([], []);
    expect(result.diagnostics).toEqual({
      inputMemoryCount: 0,
      inputAssociationCount: 0,
      invalidMemoryIdCount: 0,
      droppedAssociationCount: 0,
      validMemoryCount: 0,
      validEdgeCount: 0,
    });
  });

  it('counts memories with invalid IDs and excludes them from nodes', () => {
    const valid = makeMemory({ id: 'mem-1', name: 'Valid' });
    const invalidEmptyId = makeMemory({ id: '', name: 'Invalid Empty' });
    const invalidWhitespaceId = makeMemory({ id: '   ', name: 'Invalid Whitespace' });

    const result = buildGraphData([valid, invalidEmptyId, invalidWhitespaceId], []);

    expect(result.nodes).toHaveLength(1);
    expect(result.nodes[0].id).toBe('mem-1');
    expect(result.diagnostics.inputMemoryCount).toBe(3);
    expect(result.diagnostics.invalidMemoryIdCount).toBe(2);
    expect(result.diagnostics.validMemoryCount).toBe(1);
  });

  it('counts dropped associations that cannot connect to valid nodes', () => {
    const memories = [makeMemory({ id: 'mem-1', name: 'One' }), makeMemory({ id: '', name: 'Invalid' })];
    const associations = [
      makeAssociation({ id: 'a-valid', source_id: 'mem-1', target_id: 'mem-1' }),
      makeAssociation({ id: 'a-missing-target', source_id: 'mem-1', target_id: 'ghost' }),
      makeAssociation({ id: 'a-invalid-source', source_id: '   ', target_id: 'mem-1' }),
      makeAssociation({ id: 'a-invalid-target', source_id: 'mem-1', target_id: '' }),
    ];

    const result = buildGraphData(memories, associations);

    expect(result.edges).toHaveLength(1);
    expect(result.edges[0].id).toBe('e-a-valid');
    expect(result.diagnostics.inputAssociationCount).toBe(4);
    expect(result.diagnostics.droppedAssociationCount).toBe(3);
    expect(result.diagnostics.validEdgeCount).toBe(1);
  });
});
