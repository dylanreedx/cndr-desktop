import type { Node, Edge } from '@xyflow/svelte';
import type { Memory, MemoryAssociation } from '$lib/backend/types.js';

export interface GraphNode extends Node {
  data: {
    label: string;
    memory: Memory;
    importance: number;
    memoryType: string;
  };
}

export interface GraphEdge extends Edge {
  data: {
    association: MemoryAssociation;
    relationshipType: string;
  };
}

export function buildGraphData(
  memories: Memory[],
  associations: MemoryAssociation[]
): { nodes: GraphNode[]; edges: GraphEdge[] } {
  const nodes: GraphNode[] = memories.map((m) => ({
    id: m.id,
    type: 'default',
    position: { x: 0, y: 0 }, // Layout handled by d3-force
    data: {
      label: m.name,
      memory: m,
      importance: m.importance,
      memoryType: m.memory_type,
    },
  }));

  const memoryIds = new Set(memories.map((m) => m.id));

  const edges: GraphEdge[] = associations
    .filter((a) => memoryIds.has(a.source_id) && memoryIds.has(a.target_id))
    .map((a) => ({
      id: `e-${a.id}`,
      source: a.source_id,
      target: a.target_id,
      type: 'default',
      data: {
        association: a,
        relationshipType: a.relation,
      },
    }));

  return { nodes, edges };
}
