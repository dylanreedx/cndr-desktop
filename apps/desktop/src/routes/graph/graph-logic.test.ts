import { describe, it, expect } from 'vitest';
import {
  GRAPH_MEMORY_LIMIT,
  GRAPH_DEBOUNCE_MS,
  ALL_MEMORY_TYPES,
  MEMORY_TYPE_LABELS,
  RELATION_LABELS,
  RELATION_COLORS,
  buildGraphQueryFilters,
  adaptMemories,
  adaptAssociations,
  deriveGraphViewState,
  buildRelationshipEdgeStyle,
  importanceBorderColor,
} from './graph-logic.js';
import type { GraphFilterState, GraphViewStateInput } from './graph-logic.js';
import type { AggregatedMemory, AggregatedMemoryAssociation } from '$lib/backend/types.js';

// =============================================================================
// Fixture Builders
// =============================================================================

function makeAggregatedMemory(overrides?: Partial<AggregatedMemory>): AggregatedMemory {
  return {
    _id: 'mem-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _projectId: 'project-1',
    _parsedTags: [],
    _effectiveImportance: 0.5,
    _isLegacy: false,
    id: 'mem-1',
    project_id: 'project-1',
    name: 'Test Memory',
    content: 'Some content',
    tags: null,
    memory_type: 'general',
    importance: 0.5,
    access_count: 0,
    created_at: 1000,
    last_accessed_at: null,
    ...overrides,
  };
}

function makeAggregatedAssociation(
  overrides?: Partial<AggregatedMemoryAssociation>
): AggregatedMemoryAssociation {
  return {
    _id: 'assoc-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _sourceMemoryId: 'mem-1',
    _targetMemoryId: 'mem-2',
    id: 'assoc-1',
    source_id: 'mem-1',
    target_id: 'mem-2',
    relation: 'related_to',
    created_at: 1000,
    ...overrides,
  };
}

function makeFilterState(overrides?: Partial<GraphFilterState>): GraphFilterState {
  return {
    memoryType: '',
    minImportance: 0,
    searchQuery: '',
    ...overrides,
  };
}

function makeViewStateInput(overrides?: Partial<GraphViewStateInput>): GraphViewStateInput {
  return {
    isLoading: false,
    hasQueryError: false,
    rawMemoryCount: 0,
    filteredMemoryCount: 0,
    graphNodeCount: 0,
    layoutNodeCount: 0,
    hasActiveFilters: false,
    ...overrides,
  };
}

// =============================================================================
// Constants
// =============================================================================

describe('GRAPH_MEMORY_LIMIT', () => {
  it('is exactly 150', () => {
    expect(GRAPH_MEMORY_LIMIT).toBe(150);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(GRAPH_MEMORY_LIMIT)).toBe(true);
    expect(GRAPH_MEMORY_LIMIT).toBeGreaterThan(0);
  });
});

describe('GRAPH_DEBOUNCE_MS', () => {
  it('is exactly 300', () => {
    expect(GRAPH_DEBOUNCE_MS).toBe(300);
  });

  it('is a positive number', () => {
    expect(GRAPH_DEBOUNCE_MS).toBeGreaterThan(0);
  });
});

describe('ALL_MEMORY_TYPES', () => {
  it('is an array', () => {
    expect(Array.isArray(ALL_MEMORY_TYPES)).toBe(true);
  });

  it('contains all seven expected types', () => {
    expect(ALL_MEMORY_TYPES).toContain('general');
    expect(ALL_MEMORY_TYPES).toContain('pattern');
    expect(ALL_MEMORY_TYPES).toContain('decision');
    expect(ALL_MEMORY_TYPES).toContain('gotcha');
    expect(ALL_MEMORY_TYPES).toContain('preference');
    expect(ALL_MEMORY_TYPES).toContain('architecture');
    expect(ALL_MEMORY_TYPES).toContain('convention');
  });

  it('has exactly 7 entries', () => {
    expect(ALL_MEMORY_TYPES).toHaveLength(7);
  });
});

describe('MEMORY_TYPE_LABELS', () => {
  it('has a label for each type in ALL_MEMORY_TYPES', () => {
    for (const type of ALL_MEMORY_TYPES) {
      expect(MEMORY_TYPE_LABELS[type]).toBeDefined();
      expect(typeof MEMORY_TYPE_LABELS[type]).toBe('string');
      expect(MEMORY_TYPE_LABELS[type].length).toBeGreaterThan(0);
    }
  });

  it('general maps to "General"', () => {
    expect(MEMORY_TYPE_LABELS['general']).toBe('General');
  });

  it('pattern maps to "Pattern"', () => {
    expect(MEMORY_TYPE_LABELS['pattern']).toBe('Pattern');
  });

  it('decision maps to "Decision"', () => {
    expect(MEMORY_TYPE_LABELS['decision']).toBe('Decision');
  });
});

describe('RELATION_LABELS', () => {
  it('has entries for the four standard relation types', () => {
    expect(RELATION_LABELS['updates']).toBeDefined();
    expect(RELATION_LABELS['contradicts']).toBeDefined();
    expect(RELATION_LABELS['related_to']).toBeDefined();
    expect(RELATION_LABELS['part_of']).toBeDefined();
  });

  it('updates maps to "Updates"', () => {
    expect(RELATION_LABELS['updates']).toBe('Updates');
  });

  it('contradicts maps to "Contradicts"', () => {
    expect(RELATION_LABELS['contradicts']).toBe('Contradicts');
  });

  it('related_to maps to "Related To"', () => {
    expect(RELATION_LABELS['related_to']).toBe('Related To');
  });

  it('part_of maps to "Part Of"', () => {
    expect(RELATION_LABELS['part_of']).toBe('Part Of');
  });
});

describe('RELATION_COLORS', () => {
  it('has color entries for the four standard relation types', () => {
    expect(RELATION_COLORS['updates']).toBeDefined();
    expect(RELATION_COLORS['contradicts']).toBeDefined();
    expect(RELATION_COLORS['related_to']).toBeDefined();
    expect(RELATION_COLORS['part_of']).toBeDefined();
  });

  it('all color values are non-empty strings', () => {
    for (const key of Object.keys(RELATION_COLORS)) {
      expect(typeof RELATION_COLORS[key]).toBe('string');
      expect(RELATION_COLORS[key].length).toBeGreaterThan(0);
    }
  });

  it('updates color is blue (#3b82f6)', () => {
    expect(RELATION_COLORS['updates']).toBe('#3b82f6');
  });

  it('contradicts color is red (#ef4444)', () => {
    expect(RELATION_COLORS['contradicts']).toBe('#ef4444');
  });

  it('related_to color is violet (#8b5cf6)', () => {
    expect(RELATION_COLORS['related_to']).toBe('#8b5cf6');
  });

  it('part_of color is emerald (#10b981)', () => {
    expect(RELATION_COLORS['part_of']).toBe('#10b981');
  });
});

// =============================================================================
// buildGraphQueryFilters
// =============================================================================

describe('buildGraphQueryFilters', () => {
  it('returns an object with memoryFilters and associationFilters', () => {
    const result = buildGraphQueryFilters(makeFilterState());
    expect(result).toHaveProperty('memoryFilters');
    expect(result).toHaveProperty('associationFilters');
  });

  it('empty state: memoryType maps to null', () => {
    const result = buildGraphQueryFilters(makeFilterState({ memoryType: '' }));
    expect(result.memoryFilters.memoryType).toBeNull();
  });

  it('empty state: minImportance=0 maps to null', () => {
    const result = buildGraphQueryFilters(makeFilterState({ minImportance: 0 }));
    expect(result.memoryFilters.minImportance).toBeNull();
  });

  it('empty state: memoryFilters.limit is GRAPH_MEMORY_LIMIT', () => {
    const result = buildGraphQueryFilters(makeFilterState());
    expect(result.memoryFilters.limit).toBe(GRAPH_MEMORY_LIMIT);
  });

  it('empty state: associationFilters.limit is GRAPH_MEMORY_LIMIT * 2', () => {
    const result = buildGraphQueryFilters(makeFilterState());
    expect(result.associationFilters.limit).toBe(GRAPH_MEMORY_LIMIT * 2);
  });

  it('populated memoryType is threaded through to memoryFilters', () => {
    const result = buildGraphQueryFilters(makeFilterState({ memoryType: 'pattern' }));
    expect(result.memoryFilters.memoryType).toBe('pattern');
  });

  it('minImportance=0.5 is threaded through to memoryFilters', () => {
    const result = buildGraphQueryFilters(makeFilterState({ minImportance: 0.5 }));
    expect(result.memoryFilters.minImportance).toBe(0.5);
  });

  it('minImportance > 0 is always passed through', () => {
    const result = buildGraphQueryFilters(makeFilterState({ minImportance: 0.1 }));
    expect(result.memoryFilters.minImportance).toBe(0.1);
  });

  it('minImportance=0 produces null (not 0)', () => {
    const result = buildGraphQueryFilters(makeFilterState({ minImportance: 0 }));
    expect(result.memoryFilters.minImportance).toBeNull();
    expect(result.memoryFilters.minImportance).not.toBe(0);
  });

  it('all memory types are threaded through correctly', () => {
    for (const type of ALL_MEMORY_TYPES) {
      const result = buildGraphQueryFilters(makeFilterState({ memoryType: type }));
      expect(result.memoryFilters.memoryType).toBe(type);
    }
  });

  it('empty state produces correct defaults: memoryType null, minImportance null', () => {
    const result = buildGraphQueryFilters(makeFilterState());
    expect(result.memoryFilters.memoryType).toBeNull();
    expect(result.memoryFilters.minImportance).toBeNull();
    expect(result.memoryFilters.limit).toBe(GRAPH_MEMORY_LIMIT);
    expect(result.associationFilters.limit).toBe(GRAPH_MEMORY_LIMIT * 2);
  });
});

// =============================================================================
// adaptMemories
// =============================================================================

describe('adaptMemories', () => {
  it('returns empty array for empty input', () => {
    expect(adaptMemories([])).toEqual([]);
  });

  it('maps _id to id', () => {
    const mem = makeAggregatedMemory({ _id: 'agg-id-999' });
    const result = adaptMemories([mem]);
    expect(result[0].id).toBe('agg-id-999');
  });

  it('maps _effectiveImportance to importance', () => {
    const mem = makeAggregatedMemory({ _effectiveImportance: 0.75 });
    const result = adaptMemories([mem]);
    expect(result[0].importance).toBe(0.75);
  });

  it('maps _projectId to project_id', () => {
    const mem = makeAggregatedMemory({ _projectId: 'proj-xyz' });
    const result = adaptMemories([mem]);
    expect(result[0].project_id).toBe('proj-xyz');
  });

  it('preserves name field', () => {
    const mem = makeAggregatedMemory({ name: 'My Memory' });
    const result = adaptMemories([mem]);
    expect(result[0].name).toBe('My Memory');
  });

  it('preserves content field', () => {
    const mem = makeAggregatedMemory({ content: 'Content body' });
    const result = adaptMemories([mem]);
    expect(result[0].content).toBe('Content body');
  });

  it('preserves tags field', () => {
    const mem = makeAggregatedMemory({ tags: '["a","b"]' });
    const result = adaptMemories([mem]);
    expect(result[0].tags).toBe('["a","b"]');
  });

  it('preserves memory_type field', () => {
    const mem = makeAggregatedMemory({ memory_type: 'pattern' });
    const result = adaptMemories([mem]);
    expect(result[0].memory_type).toBe('pattern');
  });

  it('preserves access_count field', () => {
    const mem = makeAggregatedMemory({ access_count: 42 });
    const result = adaptMemories([mem]);
    expect(result[0].access_count).toBe(42);
  });

  it('preserves created_at field', () => {
    const mem = makeAggregatedMemory({ created_at: 9999 });
    const result = adaptMemories([mem]);
    expect(result[0].created_at).toBe(9999);
  });

  it('preserves last_accessed_at field', () => {
    const mem = makeAggregatedMemory({ last_accessed_at: 12345 });
    const result = adaptMemories([mem]);
    expect(result[0].last_accessed_at).toBe(12345);
  });

  it('handles last_accessed_at = null', () => {
    const mem = makeAggregatedMemory({ last_accessed_at: null });
    const result = adaptMemories([mem]);
    expect(result[0].last_accessed_at).toBeNull();
  });

  it('maps multiple memories in order', () => {
    const mems = [
      makeAggregatedMemory({ _id: 'id-1' }),
      makeAggregatedMemory({ _id: 'id-2' }),
      makeAggregatedMemory({ _id: 'id-3' }),
    ];
    const result = adaptMemories(mems);
    expect(result).toHaveLength(3);
    expect(result[0].id).toBe('id-1');
    expect(result[1].id).toBe('id-2');
    expect(result[2].id).toBe('id-3');
  });

  it('_effectiveImportance 0.0 is correctly mapped', () => {
    const mem = makeAggregatedMemory({ _effectiveImportance: 0.0 });
    const result = adaptMemories([mem]);
    expect(result[0].importance).toBe(0.0);
  });

  it('_effectiveImportance 1.0 is correctly mapped', () => {
    const mem = makeAggregatedMemory({ _effectiveImportance: 1.0 });
    const result = adaptMemories([mem]);
    expect(result[0].importance).toBe(1.0);
  });

  it('does not include aggregated-only fields in output', () => {
    const mem = makeAggregatedMemory();
    const result = adaptMemories([mem]);
    const output = result[0] as unknown as Record<string, unknown>;
    expect(output['_id']).toBeUndefined();
    expect(output['_effectiveImportance']).toBeUndefined();
    expect(output['_projectId']).toBeUndefined();
    expect(output['_parsedTags']).toBeUndefined();
  });
});

// =============================================================================
// adaptAssociations
// =============================================================================

describe('adaptAssociations', () => {
  it('returns empty array for empty input', () => {
    expect(adaptAssociations([])).toEqual([]);
  });

  it('maps _id to id', () => {
    const assoc = makeAggregatedAssociation({ _id: 'agg-assoc-99' });
    const result = adaptAssociations([assoc]);
    expect(result[0].id).toBe('agg-assoc-99');
  });

  it('maps _sourceMemoryId to source_id', () => {
    const assoc = makeAggregatedAssociation({ _sourceMemoryId: 'source-mem-abc' });
    const result = adaptAssociations([assoc]);
    expect(result[0].source_id).toBe('source-mem-abc');
  });

  it('maps _targetMemoryId to target_id', () => {
    const assoc = makeAggregatedAssociation({ _targetMemoryId: 'target-mem-xyz' });
    const result = adaptAssociations([assoc]);
    expect(result[0].target_id).toBe('target-mem-xyz');
  });

  it('preserves relation field', () => {
    const assoc = makeAggregatedAssociation({ relation: 'contradicts' });
    const result = adaptAssociations([assoc]);
    expect(result[0].relation).toBe('contradicts');
  });

  it('preserves created_at field', () => {
    const assoc = makeAggregatedAssociation({ created_at: 5555 });
    const result = adaptAssociations([assoc]);
    expect(result[0].created_at).toBe(5555);
  });

  it('maps multiple associations in order', () => {
    const assocs = [
      makeAggregatedAssociation({ _id: 'a-1' }),
      makeAggregatedAssociation({ _id: 'a-2' }),
      makeAggregatedAssociation({ _id: 'a-3' }),
    ];
    const result = adaptAssociations(assocs);
    expect(result).toHaveLength(3);
    expect(result[0].id).toBe('a-1');
    expect(result[1].id).toBe('a-2');
    expect(result[2].id).toBe('a-3');
  });

  it('all four relation types are preserved', () => {
    const relations = ['updates', 'contradicts', 'related_to', 'part_of'] as const;
    for (const rel of relations) {
      const assoc = makeAggregatedAssociation({ relation: rel });
      const result = adaptAssociations([assoc]);
      expect(result[0].relation).toBe(rel);
    }
  });

  it('does not include aggregated-only fields in output', () => {
    const assoc = makeAggregatedAssociation();
    const result = adaptAssociations([assoc]);
    const output = result[0] as unknown as Record<string, unknown>;
    expect(output['_id']).toBeUndefined();
    expect(output['_sourceMemoryId']).toBeUndefined();
    expect(output['_targetMemoryId']).toBeUndefined();
  });
});

// =============================================================================
// deriveGraphViewState
// =============================================================================

describe('deriveGraphViewState', () => {
  it('returns loading when loading is active (highest precedence)', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        isLoading: true,
        hasQueryError: true,
        rawMemoryCount: 10,
        filteredMemoryCount: 10,
        graphNodeCount: 10,
        layoutNodeCount: 10,
      })
    );
    expect(state).toBe('loading');
  });

  it('returns query_error when not loading and query failed', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        hasQueryError: true,
        rawMemoryCount: 10,
        filteredMemoryCount: 10,
        graphNodeCount: 10,
        layoutNodeCount: 10,
      })
    );
    expect(state).toBe('query_error');
  });

  it('returns empty_dataset when no memories and no active filters', () => {
    const state = deriveGraphViewState(makeViewStateInput());
    expect(state).toBe('empty_dataset');
  });

  it('returns empty_filtered when no memories and filters are active', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        hasActiveFilters: true,
      })
    );
    expect(state).toBe('empty_filtered');
  });

  it('returns empty_filtered when search/filter removes all memories from a non-empty raw set', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        rawMemoryCount: 8,
        filteredMemoryCount: 0,
        hasActiveFilters: true,
      })
    );
    expect(state).toBe('empty_filtered');
  });

  it('returns pipeline_error when memories exist but graph nodes collapse to zero', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        rawMemoryCount: 3,
        filteredMemoryCount: 3,
        graphNodeCount: 0,
        layoutNodeCount: 0,
      })
    );
    expect(state).toBe('pipeline_error');
  });

  it('returns pipeline_error when layout nodes collapse to zero', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        rawMemoryCount: 3,
        filteredMemoryCount: 3,
        graphNodeCount: 3,
        layoutNodeCount: 0,
      })
    );
    expect(state).toBe('pipeline_error');
  });

  it('returns ready when graph has renderable nodes and no loading/errors', () => {
    const state = deriveGraphViewState(
      makeViewStateInput({
        rawMemoryCount: 5,
        filteredMemoryCount: 5,
        graphNodeCount: 5,
        layoutNodeCount: 5,
      })
    );
    expect(state).toBe('ready');
  });
});

// =============================================================================
// buildRelationshipEdgeStyle
// =============================================================================

describe('buildRelationshipEdgeStyle', () => {
  it('returns a style string for known relations', () => {
    expect(buildRelationshipEdgeStyle('updates')).toBe('stroke: #3b82f6; stroke-width: 2;');
    expect(buildRelationshipEdgeStyle('contradicts')).toBe('stroke: #ef4444; stroke-width: 2;');
    expect(buildRelationshipEdgeStyle('related_to')).toBe('stroke: #8b5cf6; stroke-width: 2;');
    expect(buildRelationshipEdgeStyle('part_of')).toBe('stroke: #10b981; stroke-width: 2;');
  });

  it('falls back to neutral color when relation is unknown or missing', () => {
    expect(buildRelationshipEdgeStyle('unknown')).toBe('stroke: #6b7280; stroke-width: 2;');
    expect(buildRelationshipEdgeStyle(undefined)).toBe('stroke: #6b7280; stroke-width: 2;');
    expect(buildRelationshipEdgeStyle(null)).toBe('stroke: #6b7280; stroke-width: 2;');
  });
});

// =============================================================================
// importanceBorderColor
// =============================================================================

describe('importanceBorderColor', () => {
  it('returns red for importance >= 0.8 (critical)', () => {
    expect(importanceBorderColor(0.8)).toBe('#ef4444');
    expect(importanceBorderColor(1.0)).toBe('#ef4444');
    expect(importanceBorderColor(0.95)).toBe('#ef4444');
  });

  it('returns orange for importance >= 0.6 and < 0.8 (high)', () => {
    expect(importanceBorderColor(0.6)).toBe('#f97316');
    expect(importanceBorderColor(0.7)).toBe('#f97316');
    expect(importanceBorderColor(0.79)).toBe('#f97316');
  });

  it('returns yellow for importance >= 0.3 and < 0.6 (medium)', () => {
    expect(importanceBorderColor(0.3)).toBe('#eab308');
    expect(importanceBorderColor(0.5)).toBe('#eab308');
    expect(importanceBorderColor(0.59)).toBe('#eab308');
  });

  it('returns gray for importance < 0.3 (low)', () => {
    expect(importanceBorderColor(0.0)).toBe('#6b7280');
    expect(importanceBorderColor(0.1)).toBe('#6b7280');
    expect(importanceBorderColor(0.29)).toBe('#6b7280');
  });

  it('always returns a hex color string', () => {
    for (const val of [0, 0.1, 0.3, 0.6, 0.8, 1.0]) {
      const color = importanceBorderColor(val);
      expect(color).toMatch(/^#[0-9a-f]{6}$/);
    }
  });
});
