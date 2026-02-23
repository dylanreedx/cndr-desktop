import { describe, it, expect } from 'vitest';
import {
  DEFAULT_RELATION,
  groupAssociationsByRelation,
  resolveAssociationTargetId,
} from './memory-detail-logic.js';
import type { AggregatedMemoryAssociation } from '$lib/backend/types.js';

// =============================================================================
// Fixture builders
// =============================================================================

function makeAssoc(overrides: Partial<AggregatedMemoryAssociation> = {}): AggregatedMemoryAssociation {
  return {
    _id: 'assoc-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    _sourceMemoryId: 'mem-source',
    _targetMemoryId: 'mem-target',
    id: 'assoc-1',
    source_id: 'mem-source',
    target_id: 'mem-target',
    relation: 'related_to',
    created_at: 1000,
    ...overrides,
  };
}

// =============================================================================
// DEFAULT_RELATION constant
// =============================================================================

describe('DEFAULT_RELATION', () => {
  it('is "related_to"', () => {
    expect(DEFAULT_RELATION).toBe('related_to');
  });

  it('is a non-empty string', () => {
    expect(typeof DEFAULT_RELATION).toBe('string');
    expect(DEFAULT_RELATION.length).toBeGreaterThan(0);
  });
});

// =============================================================================
// groupAssociationsByRelation
// =============================================================================

describe('groupAssociationsByRelation', () => {
  it('returns an empty object for an empty array', () => {
    expect(groupAssociationsByRelation([])).toEqual({});
  });

  it('groups a single association under its relation', () => {
    const assoc = makeAssoc({ _id: 'a1', relation: 'updates' });
    const result = groupAssociationsByRelation([assoc]);
    expect(result).toHaveProperty('updates');
    expect(result['updates']).toHaveLength(1);
    expect(result['updates'][0]).toBe(assoc);
  });

  it('groups multiple associations with the same relation together', () => {
    const a1 = makeAssoc({ _id: 'a1', relation: 'related_to' });
    const a2 = makeAssoc({ _id: 'a2', relation: 'related_to' });
    const a3 = makeAssoc({ _id: 'a3', relation: 'related_to' });
    const result = groupAssociationsByRelation([a1, a2, a3]);
    expect(result['related_to']).toHaveLength(3);
  });

  it('creates separate groups for distinct relations', () => {
    const a1 = makeAssoc({ _id: 'a1', relation: 'related_to' });
    const a2 = makeAssoc({ _id: 'a2', relation: 'updates' });
    const a3 = makeAssoc({ _id: 'a3', relation: 'contradicts' });
    const result = groupAssociationsByRelation([a1, a2, a3]);
    expect(Object.keys(result)).toHaveLength(3);
    expect(result['related_to']).toHaveLength(1);
    expect(result['updates']).toHaveLength(1);
    expect(result['contradicts']).toHaveLength(1);
  });

  it('groups "updates" and "related_to" associations into separate buckets', () => {
    const a1 = makeAssoc({ _id: 'a1', relation: 'updates' });
    const a2 = makeAssoc({ _id: 'a2', relation: 'related_to' });
    const a3 = makeAssoc({ _id: 'a3', relation: 'updates' });
    const result = groupAssociationsByRelation([a1, a2, a3]);
    expect(result['updates']).toHaveLength(2);
    expect(result['related_to']).toHaveLength(1);
  });

  it('groups all four known relation types correctly', () => {
    const relations = ['updates', 'contradicts', 'related_to', 'part_of'] as const;
    const assocs = relations.map((rel, i) =>
      makeAssoc({ _id: `a${i}`, relation: rel })
    );
    const result = groupAssociationsByRelation(assocs);
    for (const rel of relations) {
      expect(result[rel]).toHaveLength(1);
    }
  });

  it('preserves association object identity (same reference in output)', () => {
    const assoc = makeAssoc({ _id: 'a1', relation: 'part_of' });
    const result = groupAssociationsByRelation([assoc]);
    expect(result['part_of'][0]).toBe(assoc);
  });

  it('preserves insertion order within each group', () => {
    const a1 = makeAssoc({ _id: 'a1', relation: 'related_to', created_at: 100 });
    const a2 = makeAssoc({ _id: 'a2', relation: 'related_to', created_at: 200 });
    const a3 = makeAssoc({ _id: 'a3', relation: 'related_to', created_at: 300 });
    const result = groupAssociationsByRelation([a1, a2, a3]);
    const group = result['related_to'];
    expect(group[0]._id).toBe('a1');
    expect(group[1]._id).toBe('a2');
    expect(group[2]._id).toBe('a3');
  });

  it('does not add extra keys beyond the relations present', () => {
    const a1 = makeAssoc({ _id: 'a1', relation: 'updates' });
    const result = groupAssociationsByRelation([a1]);
    expect(Object.keys(result)).toEqual(['updates']);
  });

  it('returns a plain object (not an array)', () => {
    const result = groupAssociationsByRelation([makeAssoc()]);
    expect(typeof result).toBe('object');
    expect(Array.isArray(result)).toBe(false);
  });

  it('all associations appear exactly once across all groups', () => {
    const assocs = [
      makeAssoc({ _id: 'a1', relation: 'related_to' }),
      makeAssoc({ _id: 'a2', relation: 'updates' }),
      makeAssoc({ _id: 'a3', relation: 'related_to' }),
      makeAssoc({ _id: 'a4', relation: 'contradicts' }),
    ];
    const result = groupAssociationsByRelation(assocs);
    const all = Object.values(result).flat();
    expect(all).toHaveLength(4);
    const ids = all.map((a) => a._id);
    expect(ids).toContain('a1');
    expect(ids).toContain('a2');
    expect(ids).toContain('a3');
    expect(ids).toContain('a4');
  });

  // Null/undefined relation handling — falls back to DEFAULT_RELATION
  it('uses DEFAULT_RELATION ("related_to") when relation field is null/undefined', () => {
    // Cast to bypass TS — runtime JS may have null/undefined from backend
    const assoc = makeAssoc({ _id: 'a-null', relation: null as unknown as 'related_to' });
    const result = groupAssociationsByRelation([assoc]);
    expect(result[DEFAULT_RELATION]).toHaveLength(1);
  });

  it('mixes null-relation associations into DEFAULT_RELATION group with explicit related_to', () => {
    const a1 = makeAssoc({ _id: 'a1', relation: 'related_to' });
    const a2 = makeAssoc({ _id: 'a2', relation: null as unknown as 'related_to' });
    const result = groupAssociationsByRelation([a1, a2]);
    expect(result['related_to']).toHaveLength(2);
  });
});

// =============================================================================
// resolveAssociationTargetId
// =============================================================================

describe('resolveAssociationTargetId', () => {
  it('returns _sourceMemoryId when selectedId equals _targetMemoryId', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-A', _targetMemoryId: 'mem-B' });
    // selectedId is the target → return the source
    expect(resolveAssociationTargetId(assoc, 'mem-B')).toBe('mem-A');
  });

  it('returns _targetMemoryId when selectedId equals _sourceMemoryId', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-A', _targetMemoryId: 'mem-B' });
    // selectedId is the source → return the target
    expect(resolveAssociationTargetId(assoc, 'mem-A')).toBe('mem-B');
  });

  it('returns _targetMemoryId when selectedId does not match either end', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-A', _targetMemoryId: 'mem-B' });
    // selectedId is something else → default: return target
    expect(resolveAssociationTargetId(assoc, 'mem-UNKNOWN')).toBe('mem-B');
  });

  it('returns _targetMemoryId when selectedId is an empty string', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-A', _targetMemoryId: 'mem-B' });
    expect(resolveAssociationTargetId(assoc, '')).toBe('mem-B');
  });

  it('handles the case where source and target are the same ID (self-loop)', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-X', _targetMemoryId: 'mem-X' });
    // target === selectedId, so return source (which is also mem-X)
    expect(resolveAssociationTargetId(assoc, 'mem-X')).toBe('mem-X');
  });

  it('is case-sensitive: "Mem-B" does not match "mem-B"', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-A', _targetMemoryId: 'mem-B' });
    // "Mem-B" !== "mem-B", so target is returned
    expect(resolveAssociationTargetId(assoc, 'Mem-B')).toBe('mem-B');
  });

  it('always returns a string', () => {
    const assoc = makeAssoc({ _sourceMemoryId: 'mem-A', _targetMemoryId: 'mem-B' });
    expect(typeof resolveAssociationTargetId(assoc, 'mem-A')).toBe('string');
    expect(typeof resolveAssociationTargetId(assoc, 'mem-B')).toBe('string');
    expect(typeof resolveAssociationTargetId(assoc, 'other')).toBe('string');
  });

  it('returns the source when selected is the target (directional inversion)', () => {
    // Simulate: memory "current" is the target, association points to it from "other"
    const assoc = makeAssoc({ _sourceMemoryId: 'other-mem', _targetMemoryId: 'current-mem' });
    expect(resolveAssociationTargetId(assoc, 'current-mem')).toBe('other-mem');
  });

  it('returns the target when selected is the source (normal direction)', () => {
    // Simulate: memory "current" is the source, association points to "linked-mem"
    const assoc = makeAssoc({ _sourceMemoryId: 'current-mem', _targetMemoryId: 'linked-mem' });
    expect(resolveAssociationTargetId(assoc, 'current-mem')).toBe('linked-mem');
  });

  it('handles UUIDs correctly', () => {
    const sourceId = '123e4567-e89b-12d3-a456-426614174000';
    const targetId = '987fcdeb-51a2-43f7-b987-654321abcdef';
    const assoc = makeAssoc({ _sourceMemoryId: sourceId, _targetMemoryId: targetId });
    expect(resolveAssociationTargetId(assoc, targetId)).toBe(sourceId);
    expect(resolveAssociationTargetId(assoc, sourceId)).toBe(targetId);
  });
});
