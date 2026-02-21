import { describe, it, expect } from 'vitest';
import {
  MEMORIES_LIMIT,
  SEARCH_DEBOUNCE_MS,
  SEARCH_MIN_LENGTH,
  ALL_MEMORY_TYPES,
  MEMORY_TYPE_LABELS,
  buildBrowseFilters,
  buildSearchFilters,
  isSearchMode,
  memoryTypeLabel,
  importanceDotClass,
} from './memories-logic.js';
import type { MemoriesFilterState } from './memories-logic.js';

// =============================================================================
// Helpers
// =============================================================================

function makeFilterState(overrides: Partial<MemoriesFilterState> = {}): MemoriesFilterState {
  return {
    memoryType: '',
    ...overrides,
  };
}

// =============================================================================
// MEMORIES_LIMIT
// =============================================================================

describe('MEMORIES_LIMIT', () => {
  it('is exactly 100', () => {
    expect(MEMORIES_LIMIT).toBe(100);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(MEMORIES_LIMIT)).toBe(true);
    expect(MEMORIES_LIMIT).toBeGreaterThan(0);
  });
});

// =============================================================================
// SEARCH_DEBOUNCE_MS
// =============================================================================

describe('SEARCH_DEBOUNCE_MS', () => {
  it('is exactly 300', () => {
    expect(SEARCH_DEBOUNCE_MS).toBe(300);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(SEARCH_DEBOUNCE_MS)).toBe(true);
    expect(SEARCH_DEBOUNCE_MS).toBeGreaterThan(0);
  });
});

// =============================================================================
// SEARCH_MIN_LENGTH
// =============================================================================

describe('SEARCH_MIN_LENGTH', () => {
  it('is exactly 2', () => {
    expect(SEARCH_MIN_LENGTH).toBe(2);
  });

  it('is a positive integer', () => {
    expect(Number.isInteger(SEARCH_MIN_LENGTH)).toBe(true);
    expect(SEARCH_MIN_LENGTH).toBeGreaterThan(0);
  });
});

// =============================================================================
// ALL_MEMORY_TYPES
// =============================================================================

describe('ALL_MEMORY_TYPES', () => {
  it('contains exactly 7 types', () => {
    expect(ALL_MEMORY_TYPES).toHaveLength(7);
  });

  it('contains "general"', () => {
    expect(ALL_MEMORY_TYPES).toContain('general');
  });

  it('contains "pattern"', () => {
    expect(ALL_MEMORY_TYPES).toContain('pattern');
  });

  it('contains "decision"', () => {
    expect(ALL_MEMORY_TYPES).toContain('decision');
  });

  it('contains "gotcha"', () => {
    expect(ALL_MEMORY_TYPES).toContain('gotcha');
  });

  it('contains "preference"', () => {
    expect(ALL_MEMORY_TYPES).toContain('preference');
  });

  it('contains "architecture"', () => {
    expect(ALL_MEMORY_TYPES).toContain('architecture');
  });

  it('contains "convention"', () => {
    expect(ALL_MEMORY_TYPES).toContain('convention');
  });

  it('has no duplicate values', () => {
    const unique = new Set(ALL_MEMORY_TYPES);
    expect(unique.size).toBe(ALL_MEMORY_TYPES.length);
  });

  it('is an array (not a Set or other iterable)', () => {
    expect(Array.isArray(ALL_MEMORY_TYPES)).toBe(true);
  });

  it('contains only string values', () => {
    for (const type of ALL_MEMORY_TYPES) {
      expect(typeof type).toBe('string');
    }
  });
});

// =============================================================================
// MEMORY_TYPE_LABELS
// =============================================================================

describe('MEMORY_TYPE_LABELS', () => {
  it('has a label for "general"', () => {
    expect(MEMORY_TYPE_LABELS['general']).toBeDefined();
  });

  it('has a label for "pattern"', () => {
    expect(MEMORY_TYPE_LABELS['pattern']).toBeDefined();
  });

  it('has a label for "decision"', () => {
    expect(MEMORY_TYPE_LABELS['decision']).toBeDefined();
  });

  it('has a label for "gotcha"', () => {
    expect(MEMORY_TYPE_LABELS['gotcha']).toBeDefined();
  });

  it('has a label for "preference"', () => {
    expect(MEMORY_TYPE_LABELS['preference']).toBeDefined();
  });

  it('has a label for "architecture"', () => {
    expect(MEMORY_TYPE_LABELS['architecture']).toBeDefined();
  });

  it('has a label for "convention"', () => {
    expect(MEMORY_TYPE_LABELS['convention']).toBeDefined();
  });

  it('"general" label is "General"', () => {
    expect(MEMORY_TYPE_LABELS['general']).toBe('General');
  });

  it('"pattern" label is "Pattern"', () => {
    expect(MEMORY_TYPE_LABELS['pattern']).toBe('Pattern');
  });

  it('"decision" label is "Decision"', () => {
    expect(MEMORY_TYPE_LABELS['decision']).toBe('Decision');
  });

  it('"gotcha" label is "Gotcha"', () => {
    expect(MEMORY_TYPE_LABELS['gotcha']).toBe('Gotcha');
  });

  it('"preference" label is "Preference"', () => {
    expect(MEMORY_TYPE_LABELS['preference']).toBe('Preference');
  });

  it('"architecture" label is "Architecture"', () => {
    expect(MEMORY_TYPE_LABELS['architecture']).toBe('Architecture');
  });

  it('"convention" label is "Convention"', () => {
    expect(MEMORY_TYPE_LABELS['convention']).toBe('Convention');
  });

  it('no label is an empty string', () => {
    for (const type of ALL_MEMORY_TYPES) {
      expect(MEMORY_TYPE_LABELS[type]).not.toBe('');
    }
  });

  it('every type in ALL_MEMORY_TYPES has a corresponding label', () => {
    for (const type of ALL_MEMORY_TYPES) {
      expect(MEMORY_TYPE_LABELS[type]).toBeDefined();
      expect(typeof MEMORY_TYPE_LABELS[type]).toBe('string');
      expect(MEMORY_TYPE_LABELS[type].length).toBeGreaterThan(0);
    }
  });
});

// =============================================================================
// buildBrowseFilters
// =============================================================================

describe('buildBrowseFilters', () => {
  // ---------------------------------------------------------------------------
  // limit
  // ---------------------------------------------------------------------------

  it('sets limit to MEMORIES_LIMIT (100)', () => {
    const result = buildBrowseFilters(makeFilterState());
    expect(result.limit).toBe(MEMORIES_LIMIT);
  });

  it('limit is always MEMORIES_LIMIT regardless of memoryType', () => {
    expect(buildBrowseFilters(makeFilterState({ memoryType: '' })).limit).toBe(MEMORIES_LIMIT);
    expect(buildBrowseFilters(makeFilterState({ memoryType: 'general' })).limit).toBe(MEMORIES_LIMIT);
    expect(buildBrowseFilters(makeFilterState({ memoryType: 'architecture' })).limit).toBe(MEMORIES_LIMIT);
  });

  // ---------------------------------------------------------------------------
  // memoryType — empty string → null, specific type passes through
  // ---------------------------------------------------------------------------

  it('sets memoryType to null when filterState.memoryType is empty string (all types)', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: '' }));
    expect(result.memoryType).toBeNull();
  });

  it('passes through "general" when memoryType is "general"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'general' }));
    expect(result.memoryType).toBe('general');
  });

  it('passes through "pattern" when memoryType is "pattern"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'pattern' }));
    expect(result.memoryType).toBe('pattern');
  });

  it('passes through "decision" when memoryType is "decision"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'decision' }));
    expect(result.memoryType).toBe('decision');
  });

  it('passes through "gotcha" when memoryType is "gotcha"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'gotcha' }));
    expect(result.memoryType).toBe('gotcha');
  });

  it('passes through "preference" when memoryType is "preference"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'preference' }));
    expect(result.memoryType).toBe('preference');
  });

  it('passes through "architecture" when memoryType is "architecture"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'architecture' }));
    expect(result.memoryType).toBe('architecture');
  });

  it('passes through "convention" when memoryType is "convention"', () => {
    const result = buildBrowseFilters(makeFilterState({ memoryType: 'convention' }));
    expect(result.memoryType).toBe('convention');
  });

  // ---------------------------------------------------------------------------
  // Combined / shape check
  // ---------------------------------------------------------------------------

  it('default state produces null memoryType and MEMORIES_LIMIT limit', () => {
    const result = buildBrowseFilters(makeFilterState());
    expect(result.memoryType).toBeNull();
    expect(result.limit).toBe(MEMORIES_LIMIT);
  });

  it('returns an object with memoryType and limit fields', () => {
    const result = buildBrowseFilters(makeFilterState());
    expect(result).toHaveProperty('memoryType');
    expect(result).toHaveProperty('limit');
  });

  it('each known type produces distinct non-null memoryType values', () => {
    const results = ALL_MEMORY_TYPES.map((t) =>
      buildBrowseFilters(makeFilterState({ memoryType: t })).memoryType
    );
    const unique = new Set(results);
    expect(unique.size).toBe(ALL_MEMORY_TYPES.length);
    for (const v of results) {
      expect(v).not.toBeNull();
    }
  });
});

// =============================================================================
// buildSearchFilters
// =============================================================================

describe('buildSearchFilters', () => {
  // ---------------------------------------------------------------------------
  // limit
  // ---------------------------------------------------------------------------

  it('sets limit to MEMORIES_LIMIT (100)', () => {
    const result = buildSearchFilters('hello');
    expect(result.limit).toBe(MEMORIES_LIMIT);
  });

  it('limit is always MEMORIES_LIMIT regardless of query', () => {
    expect(buildSearchFilters('').limit).toBe(MEMORIES_LIMIT);
    expect(buildSearchFilters('short').limit).toBe(MEMORIES_LIMIT);
    expect(buildSearchFilters('a very long search query string').limit).toBe(MEMORIES_LIMIT);
  });

  // ---------------------------------------------------------------------------
  // query — passed through as-is
  // ---------------------------------------------------------------------------

  it('passes the query string through unchanged', () => {
    const result = buildSearchFilters('my query');
    expect(result.query).toBe('my query');
  });

  it('passes an empty string query through unchanged', () => {
    const result = buildSearchFilters('');
    expect(result.query).toBe('');
  });

  it('passes a single-character query through unchanged', () => {
    const result = buildSearchFilters('a');
    expect(result.query).toBe('a');
  });

  it('passes a two-character query through unchanged', () => {
    const result = buildSearchFilters('ab');
    expect(result.query).toBe('ab');
  });

  it('passes a long query through unchanged', () => {
    const longQuery = 'architecture decision record for database selection';
    const result = buildSearchFilters(longQuery);
    expect(result.query).toBe(longQuery);
  });

  // ---------------------------------------------------------------------------
  // Shape check
  // ---------------------------------------------------------------------------

  it('returns an object with query and limit fields', () => {
    const result = buildSearchFilters('test');
    expect(result).toHaveProperty('query');
    expect(result).toHaveProperty('limit');
  });

  it('query and limit together have correct values', () => {
    const result = buildSearchFilters('search term');
    expect(result.query).toBe('search term');
    expect(result.limit).toBe(100);
  });
});

// =============================================================================
// isSearchMode
// =============================================================================

describe('isSearchMode', () => {
  // ---------------------------------------------------------------------------
  // Below threshold — returns false
  // ---------------------------------------------------------------------------

  it('returns false for an empty string', () => {
    expect(isSearchMode('')).toBe(false);
  });

  it('returns false for a single-character string', () => {
    expect(isSearchMode('a')).toBe(false);
  });

  it('returns false for a string of length 1 (numeric-like)', () => {
    expect(isSearchMode('x')).toBe(false);
  });

  // ---------------------------------------------------------------------------
  // At threshold (SEARCH_MIN_LENGTH = 2) — returns true
  // ---------------------------------------------------------------------------

  it('returns true for a two-character string (exactly SEARCH_MIN_LENGTH)', () => {
    expect(isSearchMode('ab')).toBe(true);
  });

  it('returns true for "go" (two chars)', () => {
    expect(isSearchMode('go')).toBe(true);
  });

  // ---------------------------------------------------------------------------
  // Above threshold — returns true
  // ---------------------------------------------------------------------------

  it('returns true for a three-character string', () => {
    expect(isSearchMode('abc')).toBe(true);
  });

  it('returns true for a longer string', () => {
    expect(isSearchMode('architecture')).toBe(true);
  });

  it('returns true for a full sentence query', () => {
    expect(isSearchMode('find all decisions about caching')).toBe(true);
  });

  // ---------------------------------------------------------------------------
  // Return type
  // ---------------------------------------------------------------------------

  it('returns a boolean for empty string', () => {
    expect(typeof isSearchMode('')).toBe('boolean');
  });

  it('returns a boolean for a valid query', () => {
    expect(typeof isSearchMode('ab')).toBe('boolean');
  });

  // ---------------------------------------------------------------------------
  // Boundary: length exactly 1 vs length exactly 2
  // ---------------------------------------------------------------------------

  it('length 1 returns false, length 2 returns true (boundary)', () => {
    expect(isSearchMode('z')).toBe(false);
    expect(isSearchMode('zz')).toBe(true);
  });
});

// =============================================================================
// memoryTypeLabel
// =============================================================================

describe('memoryTypeLabel', () => {
  // ---------------------------------------------------------------------------
  // Known types return their human-readable labels
  // ---------------------------------------------------------------------------

  it('returns "General" for "general"', () => {
    expect(memoryTypeLabel('general')).toBe('General');
  });

  it('returns "Pattern" for "pattern"', () => {
    expect(memoryTypeLabel('pattern')).toBe('Pattern');
  });

  it('returns "Decision" for "decision"', () => {
    expect(memoryTypeLabel('decision')).toBe('Decision');
  });

  it('returns "Gotcha" for "gotcha"', () => {
    expect(memoryTypeLabel('gotcha')).toBe('Gotcha');
  });

  it('returns "Preference" for "preference"', () => {
    expect(memoryTypeLabel('preference')).toBe('Preference');
  });

  it('returns "Architecture" for "architecture"', () => {
    expect(memoryTypeLabel('architecture')).toBe('Architecture');
  });

  it('returns "Convention" for "convention"', () => {
    expect(memoryTypeLabel('convention')).toBe('Convention');
  });

  // ---------------------------------------------------------------------------
  // Unknown types fall back to the raw string
  // ---------------------------------------------------------------------------

  it('returns the raw string for an unknown type', () => {
    expect(memoryTypeLabel('unknown_type')).toBe('unknown_type');
  });

  it('returns an empty string for an empty string input', () => {
    expect(memoryTypeLabel('')).toBe('');
  });

  it('returns the raw string for a novel type not in the map', () => {
    expect(memoryTypeLabel('hypothesis')).toBe('hypothesis');
  });

  it('returns the raw string for an all-caps unknown type', () => {
    expect(memoryTypeLabel('GENERAL')).toBe('GENERAL');
  });

  // ---------------------------------------------------------------------------
  // All known types produce non-empty labels
  // ---------------------------------------------------------------------------

  it('every known type produces a non-empty label', () => {
    for (const type of ALL_MEMORY_TYPES) {
      const label = memoryTypeLabel(type);
      expect(label.length).toBeGreaterThan(0);
    }
  });

  it('labels for known types differ from their raw key (are capitalised)', () => {
    // Each known type key is lowercase; the label is Title Case
    for (const type of ALL_MEMORY_TYPES) {
      const label = memoryTypeLabel(type);
      // Label should start with an uppercase letter
      expect(label[0]).toBe(label[0].toUpperCase());
    }
  });
});

// =============================================================================
// importanceDotClass
// =============================================================================

describe('importanceDotClass', () => {
  // ---------------------------------------------------------------------------
  // Explicit level mappings
  // ---------------------------------------------------------------------------

  it('returns "bg-red-500" for "critical"', () => {
    expect(importanceDotClass('critical')).toBe('bg-red-500');
  });

  it('returns "bg-orange-500" for "high"', () => {
    expect(importanceDotClass('high')).toBe('bg-orange-500');
  });

  it('returns "bg-yellow-500" for "medium"', () => {
    expect(importanceDotClass('medium')).toBe('bg-yellow-500');
  });

  it('returns "bg-muted-foreground" for "low"', () => {
    expect(importanceDotClass('low')).toBe('bg-muted-foreground');
  });

  // ---------------------------------------------------------------------------
  // Default / unknown levels fall through to "bg-muted-foreground"
  // ---------------------------------------------------------------------------

  it('returns "bg-muted-foreground" for an unknown level', () => {
    expect(importanceDotClass('unknown')).toBe('bg-muted-foreground');
  });

  it('returns "bg-muted-foreground" for an empty string', () => {
    expect(importanceDotClass('')).toBe('bg-muted-foreground');
  });

  it('returns "bg-muted-foreground" for an all-caps level string', () => {
    // "CRITICAL" is not a recognised case — falls to default
    expect(importanceDotClass('CRITICAL')).toBe('bg-muted-foreground');
  });

  // ---------------------------------------------------------------------------
  // All four named levels produce distinct bg-* class strings
  // ---------------------------------------------------------------------------

  it('all four named levels return distinct class strings', () => {
    const classes = [
      importanceDotClass('critical'),
      importanceDotClass('high'),
      importanceDotClass('medium'),
      importanceDotClass('low'),
    ];
    const unique = new Set(classes);
    expect(unique.size).toBe(4);
  });

  it('every named level returns a string starting with "bg-"', () => {
    for (const level of ['critical', 'high', 'medium', 'low']) {
      expect(importanceDotClass(level).startsWith('bg-')).toBe(true);
    }
  });

  // ---------------------------------------------------------------------------
  // Return-type invariant
  // ---------------------------------------------------------------------------

  it('always returns a non-empty string', () => {
    for (const level of ['critical', 'high', 'medium', 'low', '', 'other']) {
      expect(typeof importanceDotClass(level)).toBe('string');
      expect(importanceDotClass(level).length).toBeGreaterThan(0);
    }
  });

  it('"critical" is the only level returning "bg-red-500"', () => {
    const otherLevels = ['high', 'medium', 'low', 'unknown'];
    for (const level of otherLevels) {
      expect(importanceDotClass(level)).not.toBe('bg-red-500');
    }
  });

  it('"high" is the only named level returning "bg-orange-500"', () => {
    const otherLevels = ['critical', 'medium', 'low'];
    for (const level of otherLevels) {
      expect(importanceDotClass(level)).not.toBe('bg-orange-500');
    }
  });

  it('"medium" is the only named level returning "bg-yellow-500"', () => {
    const otherLevels = ['critical', 'high', 'low'];
    for (const level of otherLevels) {
      expect(importanceDotClass(level)).not.toBe('bg-yellow-500');
    }
  });
});
