import { describe, it, expect } from 'vitest';
import {
  QUALITY_LIMIT,
  ALL_REFLECTION_TYPES,
  REFLECTION_TYPE_LABELS,
  ISSUE_FIELDS,
  parseJsonArray,
  reflectionTypeLabel,
  reflectionTypeBadgeVariant,
  countIssues,
  buildQualityFilters,
} from './quality-logic.js';
import type { IssueFields, QualityFilterState } from './quality-logic.js';

// =============================================================================
// Helpers
// =============================================================================

function makeIssueFields(overrides: Partial<IssueFields> = {}): IssueFields {
  return {
    shortcuts_taken: null,
    tests_skipped: null,
    tests_removed: null,
    known_limitations: null,
    deferred_work: null,
    technical_debt: null,
    ...overrides,
  };
}

function makeFilterState(overrides: Partial<QualityFilterState> = {}): QualityFilterState {
  return {
    reflectionType: '',
    includeResolved: false,
    selectedProject: '',
    ...overrides,
  };
}

// =============================================================================
// QUALITY_LIMIT
// =============================================================================

describe('QUALITY_LIMIT', () => {
  it('is exactly 100', () => {
    expect(QUALITY_LIMIT).toBe(100);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(QUALITY_LIMIT)).toBe(true);
    expect(QUALITY_LIMIT).toBeGreaterThan(0);
  });
});

// =============================================================================
// ALL_REFLECTION_TYPES
// =============================================================================

describe('ALL_REFLECTION_TYPES', () => {
  it('contains exactly 3 types', () => {
    expect(ALL_REFLECTION_TYPES).toHaveLength(3);
  });

  it('contains "feature_complete"', () => {
    expect(ALL_REFLECTION_TYPES).toContain('feature_complete');
  });

  it('contains "session_complete"', () => {
    expect(ALL_REFLECTION_TYPES).toContain('session_complete');
  });

  it('contains "handoff"', () => {
    expect(ALL_REFLECTION_TYPES).toContain('handoff');
  });

  it('has no duplicate values', () => {
    const unique = new Set(ALL_REFLECTION_TYPES);
    expect(unique.size).toBe(ALL_REFLECTION_TYPES.length);
  });

  it('is an array (not a Set or other iterable)', () => {
    expect(Array.isArray(ALL_REFLECTION_TYPES)).toBe(true);
  });

  it('contains only string values', () => {
    for (const type of ALL_REFLECTION_TYPES) {
      expect(typeof type).toBe('string');
    }
  });
});

// =============================================================================
// REFLECTION_TYPE_LABELS
// =============================================================================

describe('REFLECTION_TYPE_LABELS', () => {
  it('has a label for "feature_complete"', () => {
    expect(REFLECTION_TYPE_LABELS['feature_complete']).toBeDefined();
  });

  it('has a label for "session_complete"', () => {
    expect(REFLECTION_TYPE_LABELS['session_complete']).toBeDefined();
  });

  it('has a label for "handoff"', () => {
    expect(REFLECTION_TYPE_LABELS['handoff']).toBeDefined();
  });

  it('"feature_complete" label is "Feature Complete"', () => {
    expect(REFLECTION_TYPE_LABELS['feature_complete']).toBe('Feature Complete');
  });

  it('"session_complete" label is "Session Complete"', () => {
    expect(REFLECTION_TYPE_LABELS['session_complete']).toBe('Session Complete');
  });

  it('"handoff" label is "Handoff"', () => {
    expect(REFLECTION_TYPE_LABELS['handoff']).toBe('Handoff');
  });

  it('no label is an empty string', () => {
    for (const type of ALL_REFLECTION_TYPES) {
      expect(REFLECTION_TYPE_LABELS[type]).not.toBe('');
    }
  });

  it('every type in ALL_REFLECTION_TYPES has a corresponding label', () => {
    for (const type of ALL_REFLECTION_TYPES) {
      expect(REFLECTION_TYPE_LABELS[type]).toBeDefined();
      expect(typeof REFLECTION_TYPE_LABELS[type]).toBe('string');
      expect(REFLECTION_TYPE_LABELS[type].length).toBeGreaterThan(0);
    }
  });
});

// =============================================================================
// ISSUE_FIELDS
// =============================================================================

describe('ISSUE_FIELDS', () => {
  it('contains exactly 6 entries', () => {
    expect(ISSUE_FIELDS).toHaveLength(6);
  });

  it('each entry has a key property', () => {
    for (const field of ISSUE_FIELDS) {
      expect(field).toHaveProperty('key');
    }
  });

  it('each entry has a label property', () => {
    for (const field of ISSUE_FIELDS) {
      expect(field).toHaveProperty('label');
    }
  });

  it('each key is a non-empty string', () => {
    for (const field of ISSUE_FIELDS) {
      expect(typeof field.key).toBe('string');
      expect(field.key.length).toBeGreaterThan(0);
    }
  });

  it('each label is a non-empty string', () => {
    for (const field of ISSUE_FIELDS) {
      expect(typeof field.label).toBe('string');
      expect(field.label.length).toBeGreaterThan(0);
    }
  });

  it('has no duplicate keys', () => {
    const keys = ISSUE_FIELDS.map((f) => f.key);
    const unique = new Set(keys);
    expect(unique.size).toBe(ISSUE_FIELDS.length);
  });

  it('contains "shortcuts_taken"', () => {
    expect(ISSUE_FIELDS.map((f) => f.key)).toContain('shortcuts_taken');
  });

  it('contains "tests_skipped"', () => {
    expect(ISSUE_FIELDS.map((f) => f.key)).toContain('tests_skipped');
  });

  it('contains "tests_removed"', () => {
    expect(ISSUE_FIELDS.map((f) => f.key)).toContain('tests_removed');
  });

  it('contains "known_limitations"', () => {
    expect(ISSUE_FIELDS.map((f) => f.key)).toContain('known_limitations');
  });

  it('contains "deferred_work"', () => {
    expect(ISSUE_FIELDS.map((f) => f.key)).toContain('deferred_work');
  });

  it('contains "technical_debt"', () => {
    expect(ISSUE_FIELDS.map((f) => f.key)).toContain('technical_debt');
  });

  it('"shortcuts_taken" has label "Shortcuts Taken"', () => {
    const field = ISSUE_FIELDS.find((f) => f.key === 'shortcuts_taken');
    expect(field?.label).toBe('Shortcuts Taken');
  });

  it('"tests_skipped" has label "Tests Skipped"', () => {
    const field = ISSUE_FIELDS.find((f) => f.key === 'tests_skipped');
    expect(field?.label).toBe('Tests Skipped');
  });

  it('"tests_removed" has label "Tests Removed"', () => {
    const field = ISSUE_FIELDS.find((f) => f.key === 'tests_removed');
    expect(field?.label).toBe('Tests Removed');
  });

  it('"known_limitations" has label "Known Limitations"', () => {
    const field = ISSUE_FIELDS.find((f) => f.key === 'known_limitations');
    expect(field?.label).toBe('Known Limitations');
  });

  it('"deferred_work" has label "Deferred Work"', () => {
    const field = ISSUE_FIELDS.find((f) => f.key === 'deferred_work');
    expect(field?.label).toBe('Deferred Work');
  });

  it('"technical_debt" has label "Technical Debt"', () => {
    const field = ISSUE_FIELDS.find((f) => f.key === 'technical_debt');
    expect(field?.label).toBe('Technical Debt');
  });
});

// =============================================================================
// parseJsonArray
// =============================================================================

describe('parseJsonArray', () => {
  // ---------------------------------------------------------------------------
  // Null / falsy inputs
  // ---------------------------------------------------------------------------

  it('returns [] for null', () => {
    expect(parseJsonArray(null)).toEqual([]);
  });

  it('returns [] for an empty string', () => {
    expect(parseJsonArray('')).toEqual([]);
  });

  // ---------------------------------------------------------------------------
  // Valid JSON arrays
  // ---------------------------------------------------------------------------

  it('parses a valid JSON string array', () => {
    expect(parseJsonArray('["a","b","c"]')).toEqual(['a', 'b', 'c']);
  });

  it('parses a single-element JSON array', () => {
    expect(parseJsonArray('["item"]')).toEqual(['item']);
  });

  it('parses an empty JSON array', () => {
    expect(parseJsonArray('[]')).toEqual([]);
  });

  it('parses an array with multiple strings', () => {
    expect(parseJsonArray('["foo","bar","baz"]')).toEqual(['foo', 'bar', 'baz']);
  });

  // ---------------------------------------------------------------------------
  // Non-array JSON values
  // ---------------------------------------------------------------------------

  it('returns [] for a JSON object (non-array)', () => {
    expect(parseJsonArray('{"key":"value"}')).toEqual([]);
  });

  it('returns [] for a JSON number', () => {
    expect(parseJsonArray('42')).toEqual([]);
  });

  it('returns [] for a JSON string scalar', () => {
    expect(parseJsonArray('"hello"')).toEqual([]);
  });

  it('returns [] for JSON null', () => {
    expect(parseJsonArray('null')).toEqual([]);
  });

  it('returns [] for JSON boolean true', () => {
    expect(parseJsonArray('true')).toEqual([]);
  });

  // ---------------------------------------------------------------------------
  // Malformed JSON
  // ---------------------------------------------------------------------------

  it('returns [] for malformed JSON', () => {
    expect(parseJsonArray('not json')).toEqual([]);
  });

  it('returns [] for partially-formed JSON array', () => {
    expect(parseJsonArray('["a","b"')).toEqual([]);
  });

  it('returns [] for a bare word', () => {
    expect(parseJsonArray('undefined')).toEqual([]);
  });

  // ---------------------------------------------------------------------------
  // Return type invariant
  // ---------------------------------------------------------------------------

  it('always returns an array', () => {
    for (const input of [null, '', '[]', '["x"]', 'bad', '{}']) {
      expect(Array.isArray(parseJsonArray(input))).toBe(true);
    }
  });
});

// =============================================================================
// reflectionTypeLabel
// =============================================================================

describe('reflectionTypeLabel', () => {
  // ---------------------------------------------------------------------------
  // Known types return their human-readable labels
  // ---------------------------------------------------------------------------

  it('returns "Feature Complete" for "feature_complete"', () => {
    expect(reflectionTypeLabel('feature_complete')).toBe('Feature Complete');
  });

  it('returns "Session Complete" for "session_complete"', () => {
    expect(reflectionTypeLabel('session_complete')).toBe('Session Complete');
  });

  it('returns "Handoff" for "handoff"', () => {
    expect(reflectionTypeLabel('handoff')).toBe('Handoff');
  });

  // ---------------------------------------------------------------------------
  // Unknown types fall back to the raw string
  // ---------------------------------------------------------------------------

  it('returns the raw string for an unknown type', () => {
    expect(reflectionTypeLabel('unknown_type')).toBe('unknown_type');
  });

  it('returns an empty string for an empty string input', () => {
    expect(reflectionTypeLabel('')).toBe('');
  });

  it('returns the raw string for a novel type not in the map', () => {
    expect(reflectionTypeLabel('retrospective')).toBe('retrospective');
  });

  it('returns the raw string for an all-caps unknown type', () => {
    expect(reflectionTypeLabel('HANDOFF')).toBe('HANDOFF');
  });

  // ---------------------------------------------------------------------------
  // All known types produce non-empty labels
  // ---------------------------------------------------------------------------

  it('every known type produces a non-empty label', () => {
    for (const type of ALL_REFLECTION_TYPES) {
      const label = reflectionTypeLabel(type);
      expect(label.length).toBeGreaterThan(0);
    }
  });

  it('labels for known types start with an uppercase letter', () => {
    for (const type of ALL_REFLECTION_TYPES) {
      const label = reflectionTypeLabel(type);
      expect(label[0]).toBe(label[0].toUpperCase());
    }
  });
});

// =============================================================================
// reflectionTypeBadgeVariant
// =============================================================================

describe('reflectionTypeBadgeVariant', () => {
  // ---------------------------------------------------------------------------
  // Known type → correct variant
  // ---------------------------------------------------------------------------

  it('returns "default" for "feature_complete"', () => {
    expect(reflectionTypeBadgeVariant('feature_complete')).toBe('default');
  });

  it('returns "secondary" for "session_complete"', () => {
    expect(reflectionTypeBadgeVariant('session_complete')).toBe('secondary');
  });

  it('returns "outline" for "handoff"', () => {
    expect(reflectionTypeBadgeVariant('handoff')).toBe('outline');
  });

  // ---------------------------------------------------------------------------
  // Unknown type → "outline"
  // ---------------------------------------------------------------------------

  it('returns "outline" for an unknown type', () => {
    expect(reflectionTypeBadgeVariant('unknown')).toBe('outline');
  });

  it('returns "outline" for an empty string', () => {
    expect(reflectionTypeBadgeVariant('')).toBe('outline');
  });

  it('returns "outline" for an all-caps unknown type', () => {
    expect(reflectionTypeBadgeVariant('FEATURE_COMPLETE')).toBe('outline');
  });

  // ---------------------------------------------------------------------------
  // Return type invariant
  // ---------------------------------------------------------------------------

  it('always returns a non-empty string', () => {
    for (const type of [...ALL_REFLECTION_TYPES, 'unknown', '']) {
      const variant = reflectionTypeBadgeVariant(type);
      expect(typeof variant).toBe('string');
      expect(variant.length).toBeGreaterThan(0);
    }
  });

  it('all valid variants come from the expected set', () => {
    const validVariants = new Set(['default', 'secondary', 'outline', 'destructive']);
    for (const type of [...ALL_REFLECTION_TYPES, 'unknown', '']) {
      expect(validVariants).toContain(reflectionTypeBadgeVariant(type));
    }
  });

  it('each known type produces a distinct variant from the others', () => {
    const featureVariant = reflectionTypeBadgeVariant('feature_complete');
    const sessionVariant = reflectionTypeBadgeVariant('session_complete');
    const handoffVariant = reflectionTypeBadgeVariant('handoff');
    // feature_complete → default (unique)
    expect(featureVariant).not.toBe(sessionVariant);
    expect(featureVariant).not.toBe(handoffVariant);
  });
});

// =============================================================================
// countIssues
// =============================================================================

describe('countIssues', () => {
  // ---------------------------------------------------------------------------
  // All nulls → 0
  // ---------------------------------------------------------------------------

  it('returns 0 when all fields are null', () => {
    expect(countIssues(makeIssueFields())).toBe(0);
  });

  // ---------------------------------------------------------------------------
  // Single field with items
  // ---------------------------------------------------------------------------

  it('counts items in a single non-null field', () => {
    const fields = makeIssueFields({ shortcuts_taken: '["a","b"]' });
    expect(countIssues(fields)).toBe(2);
  });

  it('counts a single item in a single field', () => {
    const fields = makeIssueFields({ tests_skipped: '["only one"]' });
    expect(countIssues(fields)).toBe(1);
  });

  // ---------------------------------------------------------------------------
  // Multiple fields with items → sum
  // ---------------------------------------------------------------------------

  it('sums items across multiple non-null fields', () => {
    const fields = makeIssueFields({
      shortcuts_taken: '["a"]',
      tests_skipped: '["b","c"]',
      known_limitations: '["d","e","f"]',
    });
    expect(countIssues(fields)).toBe(6);
  });

  it('sums items across all six fields', () => {
    const fields = makeIssueFields({
      shortcuts_taken: '["a"]',
      tests_skipped: '["b"]',
      tests_removed: '["c"]',
      known_limitations: '["d"]',
      deferred_work: '["e"]',
      technical_debt: '["f"]',
    });
    expect(countIssues(fields)).toBe(6);
  });

  // ---------------------------------------------------------------------------
  // Mixed null / non-null fields
  // ---------------------------------------------------------------------------

  it('handles mix of null and non-null fields', () => {
    const fields = makeIssueFields({
      shortcuts_taken: null,
      tests_skipped: '["x","y"]',
      tests_removed: null,
    });
    expect(countIssues(fields)).toBe(2);
  });

  it('treats an empty JSON array as 0 items for that field', () => {
    const fields = makeIssueFields({
      shortcuts_taken: '[]',
      tests_skipped: '["a","b","c"]',
    });
    expect(countIssues(fields)).toBe(3);
  });

  it('treats malformed JSON as 0 items for that field', () => {
    const fields = makeIssueFields({
      shortcuts_taken: 'not json',
      tests_skipped: '["a"]',
    });
    expect(countIssues(fields)).toBe(1);
  });

  // ---------------------------------------------------------------------------
  // Return type invariant
  // ---------------------------------------------------------------------------

  it('always returns a non-negative integer', () => {
    const result = countIssues(makeIssueFields());
    expect(Number.isInteger(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(0);
  });

  it('returns 0 for an all-empty-array reflection', () => {
    const fields = makeIssueFields({
      shortcuts_taken: '[]',
      tests_skipped: '[]',
      tests_removed: '[]',
      known_limitations: '[]',
      deferred_work: '[]',
      technical_debt: '[]',
    });
    expect(countIssues(fields)).toBe(0);
  });
});

// =============================================================================
// buildQualityFilters
// =============================================================================

describe('buildQualityFilters', () => {
  // ---------------------------------------------------------------------------
  // reflectionType — empty string → null, specific type → pass through
  // ---------------------------------------------------------------------------

  it('sets reflectionType to null when filterState.reflectionType is empty string', () => {
    const result = buildQualityFilters(makeFilterState({ reflectionType: '' }));
    expect(result.reflectionType).toBeNull();
  });

  it('passes through "feature_complete" as reflectionType', () => {
    const result = buildQualityFilters(makeFilterState({ reflectionType: 'feature_complete' }));
    expect(result.reflectionType).toBe('feature_complete');
  });

  it('passes through "session_complete" as reflectionType', () => {
    const result = buildQualityFilters(makeFilterState({ reflectionType: 'session_complete' }));
    expect(result.reflectionType).toBe('session_complete');
  });

  it('passes through "handoff" as reflectionType', () => {
    const result = buildQualityFilters(makeFilterState({ reflectionType: 'handoff' }));
    expect(result.reflectionType).toBe('handoff');
  });

  // ---------------------------------------------------------------------------
  // includeResolved — false → null, true → true
  // ---------------------------------------------------------------------------

  it('sets includeResolved to null when filterState.includeResolved is false', () => {
    const result = buildQualityFilters(makeFilterState({ includeResolved: false }));
    expect(result.includeResolved).toBeNull();
  });

  it('sets includeResolved to true when filterState.includeResolved is true', () => {
    const result = buildQualityFilters(makeFilterState({ includeResolved: true }));
    expect(result.includeResolved).toBe(true);
  });

  // ---------------------------------------------------------------------------
  // projectId — empty string → null, non-empty → pass through
  // ---------------------------------------------------------------------------

  it('sets projectId to null when selectedProject is empty string', () => {
    const result = buildQualityFilters(makeFilterState({ selectedProject: '' }));
    expect(result.projectId).toBeNull();
  });

  it('passes through a non-empty selectedProject as projectId', () => {
    const result = buildQualityFilters(makeFilterState({ selectedProject: 'proj-abc' }));
    expect(result.projectId).toBe('proj-abc');
  });

  it('passes through an arbitrary non-empty project id', () => {
    const result = buildQualityFilters(makeFilterState({ selectedProject: 'my-project-123' }));
    expect(result.projectId).toBe('my-project-123');
  });

  // ---------------------------------------------------------------------------
  // limit — always QUALITY_LIMIT
  // ---------------------------------------------------------------------------

  it('sets limit to QUALITY_LIMIT (100)', () => {
    const result = buildQualityFilters(makeFilterState());
    expect(result.limit).toBe(QUALITY_LIMIT);
  });

  it('limit is always QUALITY_LIMIT regardless of other filter values', () => {
    expect(buildQualityFilters(makeFilterState({ reflectionType: 'handoff' })).limit).toBe(QUALITY_LIMIT);
    expect(buildQualityFilters(makeFilterState({ includeResolved: true })).limit).toBe(QUALITY_LIMIT);
    expect(buildQualityFilters(makeFilterState({ selectedProject: 'proj-x' })).limit).toBe(QUALITY_LIMIT);
  });

  // ---------------------------------------------------------------------------
  // Combined / shape checks
  // ---------------------------------------------------------------------------

  it('default state produces all nulls with limit=QUALITY_LIMIT', () => {
    const result = buildQualityFilters(makeFilterState());
    expect(result.reflectionType).toBeNull();
    expect(result.includeResolved).toBeNull();
    expect(result.projectId).toBeNull();
    expect(result.limit).toBe(QUALITY_LIMIT);
  });

  it('fully specified state produces correct output', () => {
    const result = buildQualityFilters(
      makeFilterState({
        reflectionType: 'feature_complete',
        includeResolved: true,
        selectedProject: 'proj-xyz',
      }),
    );
    expect(result.reflectionType).toBe('feature_complete');
    expect(result.includeResolved).toBe(true);
    expect(result.projectId).toBe('proj-xyz');
    expect(result.limit).toBe(QUALITY_LIMIT);
  });

  it('returns an object with reflectionType, includeResolved, projectId, and limit fields', () => {
    const result = buildQualityFilters(makeFilterState());
    expect(result).toHaveProperty('reflectionType');
    expect(result).toHaveProperty('includeResolved');
    expect(result).toHaveProperty('projectId');
    expect(result).toHaveProperty('limit');
  });

  it('changing reflectionType does not affect other fields', () => {
    const base = makeFilterState({ includeResolved: true, selectedProject: 'proj-1' });
    const r1 = buildQualityFilters({ ...base, reflectionType: 'handoff' });
    const r2 = buildQualityFilters({ ...base, reflectionType: 'session_complete' });
    expect(r1.includeResolved).toBe(true);
    expect(r2.includeResolved).toBe(true);
    expect(r1.projectId).toBe('proj-1');
    expect(r2.projectId).toBe('proj-1');
  });
});
