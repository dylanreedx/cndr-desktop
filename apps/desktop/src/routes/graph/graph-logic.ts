import type {
  AggregatedMemory,
  AggregatedMemoryAssociation,
  Memory,
  MemoryAssociation,
  MemoryFilters,
  MemoryAssociationFilters,
} from '$lib/backend/types.js';

// ===================
// Constants
// ===================

export const GRAPH_MEMORY_LIMIT = 150;
export const GRAPH_DEBOUNCE_MS = 300;

export const ALL_MEMORY_TYPES: string[] = [
  'general',
  'pattern',
  'decision',
  'gotcha',
  'preference',
  'architecture',
  'convention',
];

export const MEMORY_TYPE_LABELS: Record<string, string> = {
  general: 'General',
  pattern: 'Pattern',
  decision: 'Decision',
  gotcha: 'Gotcha',
  preference: 'Preference',
  architecture: 'Architecture',
  convention: 'Convention',
};

export const RELATION_LABELS: Record<string, string> = {
  updates: 'Updates',
  contradicts: 'Contradicts',
  related_to: 'Related To',
  part_of: 'Part Of',
};

export const RELATION_COLORS: Record<string, string> = {
  updates: '#3b82f6',   // blue-500
  contradicts: '#ef4444', // red-500
  related_to: '#8b5cf6', // violet-500
  part_of: '#10b981',  // emerald-500
};

// ===================
// GraphFilterState
// ===================

export interface GraphFilterState {
  memoryType: string;
  minImportance: number;
  searchQuery: string;
}

export type GraphViewState =
  | 'loading'
  | 'query_error'
  | 'empty_dataset'
  | 'empty_filtered'
  | 'pipeline_error'
  | 'ready';

export interface GraphViewStateInput {
  isLoading: boolean;
  hasQueryError: boolean;
  rawMemoryCount: number;
  filteredMemoryCount: number;
  graphNodeCount: number;
  layoutNodeCount: number;
  hasActiveFilters: boolean;
}

// ===================
// buildGraphQueryFilters
// ===================
// Maps a GraphFilterState to filter objects for createMemoriesQuery / createMemoryAssociationsQuery.

export function buildGraphQueryFilters(state: GraphFilterState): {
  memoryFilters: MemoryFilters;
  associationFilters: MemoryAssociationFilters;
} {
  return {
    memoryFilters: {
      memoryType: state.memoryType || null,
      minImportance: state.minImportance > 0 ? state.minImportance : null,
      limit: GRAPH_MEMORY_LIMIT,
    },
    associationFilters: {
      limit: GRAPH_MEMORY_LIMIT * 2,
    },
  };
}

// ===================
// adaptMemories
// ===================
// Maps AggregatedMemory[] to Memory[] by normalizing _id → id and _effectiveImportance → importance.

export function adaptMemories(agg: AggregatedMemory[]): Memory[] {
  return agg.map((m) => ({
    id: m._id,
    project_id: m._projectId,
    name: m.name,
    content: m.content,
    tags: m.tags,
    memory_type: m.memory_type,
    importance: m._effectiveImportance,
    access_count: m.access_count,
    created_at: m.created_at,
    last_accessed_at: m.last_accessed_at,
  }));
}

// ===================
// adaptAssociations
// ===================
// Maps AggregatedMemoryAssociation[] to MemoryAssociation[] using the aggregated cross-db IDs.

export function adaptAssociations(agg: AggregatedMemoryAssociation[]): MemoryAssociation[] {
  return agg.map((a) => ({
    id: a._id,
    source_id: a._sourceMemoryId,
    target_id: a._targetMemoryId,
    relation: a.relation,
    created_at: a.created_at,
  }));
}

export function deriveGraphViewState(input: GraphViewStateInput): GraphViewState {
  if (input.isLoading) return 'loading';
  if (input.hasQueryError) return 'query_error';

  if (input.filteredMemoryCount === 0) {
    if (input.rawMemoryCount === 0) {
      return input.hasActiveFilters ? 'empty_filtered' : 'empty_dataset';
    }
    return 'empty_filtered';
  }

  if (input.graphNodeCount === 0 || input.layoutNodeCount === 0) {
    return 'pipeline_error';
  }

  return 'ready';
}

export function buildRelationshipEdgeStyle(relation: string | null | undefined): string {
  const stroke = RELATION_COLORS[relation ?? ''] ?? '#6b7280';
  return `stroke: ${stroke}; stroke-width: 2;`;
}

// ===================
// importanceBorderColor
// ===================
// Returns a CSS border color string for a given importance score.

export function importanceBorderColor(importance: number): string {
  if (importance >= 0.8) return '#ef4444'; // red-500 = critical
  if (importance >= 0.6) return '#f97316'; // orange-500 = high
  if (importance >= 0.3) return '#eab308'; // yellow-500 = medium
  return '#6b7280'; // gray-500 = low
}
