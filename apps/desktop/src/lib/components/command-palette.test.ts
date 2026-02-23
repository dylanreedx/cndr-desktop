import { describe, it, expect } from 'vitest';
import {
  labelForKind,
  routeForResult,
  displayLabel,
  groupResultsByKind,
  sortKinds,
  entityKindOrder,
} from './command-palette-utils.js';
import type { GlobalSearchResult } from '$lib/backend/types.js';

// =============================================================================
// Fixture builder
// =============================================================================

function makeResult(overrides?: Partial<GlobalSearchResult>): GlobalSearchResult {
  return {
    _entityKind: 'project',
    _rank: 0.9,
    _searchMethod: 'fts',
    _id: 'result-1',
    _sourceDb: 'db.sqlite',
    _sourceAlias: 'default',
    entity: null,
    ...overrides,
  };
}

// =============================================================================
// labelForKind
// =============================================================================

describe('labelForKind', () => {
  it('returns "Projects" for "project"', () => {
    expect(labelForKind('project')).toBe('Projects');
  });

  it('returns "Features" for "feature"', () => {
    expect(labelForKind('feature')).toBe('Features');
  });

  it('returns "Sessions" for "session"', () => {
    expect(labelForKind('session')).toBe('Sessions');
  });

  it('returns "Memories" for "memory"', () => {
    expect(labelForKind('memory')).toBe('Memories');
  });

  it('returns "Errors" for "error"', () => {
    expect(labelForKind('error')).toBe('Errors');
  });

  it('capitalizes first letter for unknown kind', () => {
    expect(labelForKind('workflow')).toBe('Workflow');
  });

  it('capitalizes first letter for unknown multi-word kind', () => {
    expect(labelForKind('custom_kind')).toBe('Custom_kind');
  });

  it('returns empty string for empty string input', () => {
    // charAt(0) of '' is '' and toUpperCase() is '', slice(1) is ''
    expect(labelForKind('')).toBe('');
  });

  it('always returns a string', () => {
    for (const kind of ['project', 'feature', 'session', 'memory', 'error', 'unknown']) {
      expect(typeof labelForKind(kind)).toBe('string');
    }
  });

  it('known kinds return pluralized labels', () => {
    expect(labelForKind('project')).toMatch(/s$/);
    expect(labelForKind('feature')).toMatch(/s$/);
    expect(labelForKind('session')).toMatch(/s$/);
    expect(labelForKind('memory')).toMatch(/s$/);
  });
});

// =============================================================================
// routeForResult
// =============================================================================

describe('routeForResult', () => {
  it('routes project to /projects/:id', () => {
    const result = makeResult({ _entityKind: 'project', _id: 'proj-1' });
    expect(routeForResult(result)).toBe('/projects/proj-1');
  });

  it('routes feature to /features/:id', () => {
    const result = makeResult({ _entityKind: 'feature', _id: 'feat-abc' });
    expect(routeForResult(result)).toBe('/features/feat-abc');
  });

  it('routes session to /projects (no id in path)', () => {
    const result = makeResult({ _entityKind: 'session', _id: 'sess-99' });
    expect(routeForResult(result)).toBe('/projects');
  });

  it('routes memory to /memories/:id', () => {
    const result = makeResult({ _entityKind: 'memory', _id: 'mem-xyz' });
    expect(routeForResult(result)).toBe('/memories/mem-xyz');
  });

  it('routes error to /quality (no id in path)', () => {
    const result = makeResult({ _entityKind: 'error', _id: 'err-1' });
    expect(routeForResult(result)).toBe('/quality');
  });

  it('routes unknown entityKind to /', () => {
    const result = makeResult({ _entityKind: 'unknown_kind', _id: 'some-id' });
    expect(routeForResult(result)).toBe('/');
  });

  it('URL-encodes special characters in project id', () => {
    const result = makeResult({ _entityKind: 'project', _id: 'proj/with spaces' });
    expect(routeForResult(result)).toBe('/projects/proj%2Fwith%20spaces');
  });

  it('URL-encodes special characters in feature id', () => {
    const result = makeResult({ _entityKind: 'feature', _id: 'feat & stuff' });
    expect(routeForResult(result)).toBe('/features/feat%20%26%20stuff');
  });

  it('URL-encodes special characters in memory id', () => {
    const result = makeResult({ _entityKind: 'memory', _id: 'mem#anchor' });
    expect(routeForResult(result)).toBe('/memories/mem%23anchor');
  });

  it('always returns a string starting with /', () => {
    for (const kind of ['project', 'feature', 'session', 'memory', 'error', 'other']) {
      const result = makeResult({ _entityKind: kind, _id: 'x' });
      expect(routeForResult(result)).toMatch(/^\//);
    }
  });

  it('plain id without special chars passes through unmodified in route', () => {
    const result = makeResult({ _entityKind: 'project', _id: 'simple-id-123' });
    expect(routeForResult(result)).toBe('/projects/simple-id-123');
  });
});

// =============================================================================
// displayLabel
// =============================================================================

describe('displayLabel', () => {
  it('returns the _id of the result', () => {
    const result = makeResult({ _id: 'my-result-id' });
    expect(displayLabel(result)).toBe('my-result-id');
  });

  it('returns empty string when _id is empty', () => {
    const result = makeResult({ _id: '' });
    expect(displayLabel(result)).toBe('');
  });

  it('does not use _sourceAlias in label', () => {
    const result = makeResult({ _id: 'id-123', _sourceAlias: 'alias-value' });
    expect(displayLabel(result)).not.toContain('alias-value');
    expect(displayLabel(result)).toBe('id-123');
  });

  it('does not use _entityKind in label', () => {
    const result = makeResult({ _id: 'id-abc', _entityKind: 'project' });
    expect(displayLabel(result)).toBe('id-abc');
  });

  it('always returns a string', () => {
    expect(typeof displayLabel(makeResult({ _id: 'x' }))).toBe('string');
  });
});

// =============================================================================
// groupResultsByKind
// =============================================================================

describe('groupResultsByKind', () => {
  it('returns empty object for empty input', () => {
    expect(groupResultsByKind([])).toEqual({});
  });

  it('groups a single result under its entityKind', () => {
    const result = makeResult({ _entityKind: 'project', _id: 'p1' });
    const groups = groupResultsByKind([result]);
    expect(groups['project']).toHaveLength(1);
    expect(groups['project'][0]).toBe(result);
  });

  it('groups multiple results of the same kind together', () => {
    const results = [
      makeResult({ _entityKind: 'feature', _id: 'f1' }),
      makeResult({ _entityKind: 'feature', _id: 'f2' }),
      makeResult({ _entityKind: 'feature', _id: 'f3' }),
    ];
    const groups = groupResultsByKind(results);
    expect(groups['feature']).toHaveLength(3);
  });

  it('separates results of different kinds', () => {
    const results = [
      makeResult({ _entityKind: 'project', _id: 'p1' }),
      makeResult({ _entityKind: 'feature', _id: 'f1' }),
      makeResult({ _entityKind: 'feature', _id: 'f2' }),
      makeResult({ _entityKind: 'session', _id: 's1' }),
    ];
    const groups = groupResultsByKind(results);
    expect(groups['project']).toHaveLength(1);
    expect(groups['feature']).toHaveLength(2);
    expect(groups['session']).toHaveLength(1);
    expect(groups['memory']).toBeUndefined();
  });

  it('handles unknown entity kinds gracefully', () => {
    const result = makeResult({ _entityKind: 'custom_type', _id: 'x1' });
    const groups = groupResultsByKind([result]);
    expect(groups['custom_type']).toHaveLength(1);
  });

  it('preserves result object references', () => {
    const result = makeResult({ _entityKind: 'project', _id: 'p1' });
    const groups = groupResultsByKind([result]);
    expect(groups['project'][0]).toBe(result);
  });

  it('total results count across groups equals input length', () => {
    const results = [
      makeResult({ _entityKind: 'project', _id: 'p1' }),
      makeResult({ _entityKind: 'feature', _id: 'f1' }),
      makeResult({ _entityKind: 'error', _id: 'e1' }),
    ];
    const groups = groupResultsByKind(results);
    const total = Object.values(groups).reduce((sum, arr) => sum + arr.length, 0);
    expect(total).toBe(3);
  });
});

// =============================================================================
// sortKinds
// =============================================================================

describe('sortKinds', () => {
  it('returns empty array for empty input', () => {
    expect(sortKinds([])).toEqual([]);
  });

  it('places known kinds in the defined order', () => {
    const kinds = ['error', 'project', 'memory', 'feature', 'session'];
    const sorted = sortKinds(kinds);
    expect(sorted).toEqual(['project', 'feature', 'session', 'memory', 'error']);
  });

  it('appends unknown kinds after known kinds', () => {
    const kinds = ['project', 'workflow', 'feature'];
    const sorted = sortKinds(kinds);
    expect(sorted[0]).toBe('project');
    expect(sorted[1]).toBe('feature');
    expect(sorted[2]).toBe('workflow');
  });

  it('handles only unknown kinds', () => {
    const kinds = ['zebra', 'alpha'];
    const sorted = sortKinds(kinds);
    // unknown kinds preserve their relative order from filter
    expect(sorted).toContain('zebra');
    expect(sorted).toContain('alpha');
    expect(sorted).toHaveLength(2);
  });

  it('subset of known kinds preserves relative order', () => {
    const kinds = ['error', 'feature'];
    const sorted = sortKinds(kinds);
    expect(sorted.indexOf('feature')).toBeLessThan(sorted.indexOf('error'));
  });

  it('returns all input kinds', () => {
    const kinds = ['project', 'feature', 'session', 'memory', 'error'];
    const sorted = sortKinds(kinds);
    expect(sorted).toHaveLength(5);
    for (const kind of kinds) {
      expect(sorted).toContain(kind);
    }
  });

  it('does not mutate the input array', () => {
    const kinds = ['error', 'project'];
    const copy = [...kinds];
    sortKinds(kinds);
    expect(kinds).toEqual(copy);
  });

  it('entityKindOrder export has expected members', () => {
    expect(entityKindOrder).toContain('project');
    expect(entityKindOrder).toContain('feature');
    expect(entityKindOrder).toContain('session');
    expect(entityKindOrder).toContain('memory');
    expect(entityKindOrder).toContain('error');
  });
});
