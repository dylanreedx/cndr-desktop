import type { AggregatedMemoryAssociation } from '$lib/backend/types.js';

// Default relation used when an association has no explicit relation field.
export const DEFAULT_RELATION = 'related_to';

/**
 * Groups an array of associations by their `relation` field.
 * Associations missing a `relation` are placed under DEFAULT_RELATION.
 */
export function groupAssociationsByRelation(
  associations: AggregatedMemoryAssociation[]
): Record<string, AggregatedMemoryAssociation[]> {
  const groups: Record<string, AggregatedMemoryAssociation[]> = {};
  for (const assoc of associations) {
    const rel = assoc.relation ?? DEFAULT_RELATION;
    if (!groups[rel]) groups[rel] = [];
    groups[rel].push(assoc);
  }
  return groups;
}

/**
 * Resolves the "other" memory ID for a bidirectional association.
 * If the current memory is the target, return the source; otherwise return the target.
 */
export function resolveAssociationTargetId(
  assoc: AggregatedMemoryAssociation,
  selectedId: string
): string {
  return assoc._targetMemoryId === selectedId ? assoc._sourceMemoryId : assoc._targetMemoryId;
}
