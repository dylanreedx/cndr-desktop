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

export interface GraphBuildDiagnostics {
  inputMemoryCount: number;
  inputAssociationCount: number;
  invalidMemoryIdCount: number;
  droppedAssociationCount: number;
  validMemoryCount: number;
  validEdgeCount: number;
}

function hasValidGraphId(id: unknown): id is string {
  return typeof id === 'string' && id.trim().length > 0;
}

export function buildGraphData(
  memories: Memory[],
  associations: MemoryAssociation[]
): { nodes: GraphNode[]; edges: GraphEdge[]; diagnostics: GraphBuildDiagnostics } {
  const validMemories = memories.filter((m) => hasValidGraphId(m.id));
  const invalidMemoryIdCount = memories.length - validMemories.length;

  const nodes: GraphNode[] = validMemories.map((m) => ({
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

  const memoryIds = new Set(validMemories.map((m) => m.id));

  const edges: GraphEdge[] = [];
  let droppedAssociationCount = 0;

  for (const association of associations) {
    if (
      !hasValidGraphId(association.source_id) ||
      !hasValidGraphId(association.target_id) ||
      !memoryIds.has(association.source_id) ||
      !memoryIds.has(association.target_id)
    ) {
      droppedAssociationCount += 1;
      continue;
    }

    edges.push({
      id: hasValidGraphId(association.id)
        ? `e-${association.id}`
        : `e-${association.source_id}-${association.target_id}-${edges.length}`,
      source: association.source_id,
      target: association.target_id,
      type: 'default',
      data: {
        association,
        relationshipType: association.relation,
      },
    });
  }

  const diagnostics: GraphBuildDiagnostics = {
    inputMemoryCount: memories.length,
    inputAssociationCount: associations.length,
    invalidMemoryIdCount,
    droppedAssociationCount,
    validMemoryCount: nodes.length,
    validEdgeCount: edges.length,
  };

  return { nodes, edges, diagnostics };
}
