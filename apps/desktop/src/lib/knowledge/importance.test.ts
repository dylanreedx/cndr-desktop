import { describe, it, expect } from 'vitest';
import { getImportanceLevel, getImportanceColor } from './importance.js';
import type { ImportanceLevel } from './importance.js';

// ============================================================
// getImportanceLevel
//
// Boundaries:
//   score < 0.3  => 'low'
//   score < 0.6  => 'medium'
//   score < 0.8  => 'high'
//   score >= 0.8 => 'critical'
// ============================================================

describe('getImportanceLevel', () => {
  // -----------------------------------------------------------
  // 'low' tier: [0, 0.3)
  // -----------------------------------------------------------
  describe("'low' tier (score < 0.3)", () => {
    it('returns "low" for score 0', () => {
      expect(getImportanceLevel(0)).toBe('low');
    });

    it('returns "low" for score 0.1', () => {
      expect(getImportanceLevel(0.1)).toBe('low');
    });

    it('returns "low" for score 0.299', () => {
      expect(getImportanceLevel(0.299)).toBe('low');
    });

    it('returns "low" for score just below 0.3 (0.2999...)', () => {
      expect(getImportanceLevel(0.2999999999)).toBe('low');
    });
  });

  // -----------------------------------------------------------
  // Boundary at 0.3: inclusive of 'medium' tier
  // -----------------------------------------------------------
  describe('boundary at 0.3', () => {
    it('returns "medium" for score exactly 0.3 (not low)', () => {
      expect(getImportanceLevel(0.3)).toBe('medium');
    });
  });

  // -----------------------------------------------------------
  // 'medium' tier: [0.3, 0.6)
  // -----------------------------------------------------------
  describe("'medium' tier (0.3 <= score < 0.6)", () => {
    it('returns "medium" for score 0.3', () => {
      expect(getImportanceLevel(0.3)).toBe('medium');
    });

    it('returns "medium" for score 0.45', () => {
      expect(getImportanceLevel(0.45)).toBe('medium');
    });

    it('returns "medium" for score 0.599', () => {
      expect(getImportanceLevel(0.599)).toBe('medium');
    });
  });

  // -----------------------------------------------------------
  // Boundary at 0.6: inclusive of 'high' tier
  // -----------------------------------------------------------
  describe('boundary at 0.6', () => {
    it('returns "high" for score exactly 0.6 (not medium)', () => {
      expect(getImportanceLevel(0.6)).toBe('high');
    });
  });

  // -----------------------------------------------------------
  // 'high' tier: [0.6, 0.8)
  // -----------------------------------------------------------
  describe("'high' tier (0.6 <= score < 0.8)", () => {
    it('returns "high" for score 0.6', () => {
      expect(getImportanceLevel(0.6)).toBe('high');
    });

    it('returns "high" for score 0.7', () => {
      expect(getImportanceLevel(0.7)).toBe('high');
    });

    it('returns "high" for score 0.799', () => {
      expect(getImportanceLevel(0.799)).toBe('high');
    });
  });

  // -----------------------------------------------------------
  // Boundary at 0.8: inclusive of 'critical' tier
  // -----------------------------------------------------------
  describe('boundary at 0.8', () => {
    it('returns "critical" for score exactly 0.8 (not high)', () => {
      expect(getImportanceLevel(0.8)).toBe('critical');
    });
  });

  // -----------------------------------------------------------
  // 'critical' tier: [0.8, ...]
  // -----------------------------------------------------------
  describe("'critical' tier (score >= 0.8)", () => {
    it('returns "critical" for score 0.8', () => {
      expect(getImportanceLevel(0.8)).toBe('critical');
    });

    it('returns "critical" for score 0.9', () => {
      expect(getImportanceLevel(0.9)).toBe('critical');
    });

    it('returns "critical" for score 1.0', () => {
      expect(getImportanceLevel(1.0)).toBe('critical');
    });

    it('returns "critical" for score above 1.0 (e.g. 1.5)', () => {
      expect(getImportanceLevel(1.5)).toBe('critical');
    });
  });
});

// ============================================================
// getImportanceColor
//
// Maps ImportanceLevel -> Tailwind CSS class string
// ============================================================

describe('getImportanceColor', () => {
  it('returns "text-red-500" for "critical"', () => {
    expect(getImportanceColor('critical')).toBe('text-red-500');
  });

  it('returns "text-orange-500" for "high"', () => {
    expect(getImportanceColor('high')).toBe('text-orange-500');
  });

  it('returns "text-yellow-500" for "medium"', () => {
    expect(getImportanceColor('medium')).toBe('text-yellow-500');
  });

  it('returns "text-muted-foreground" for "low"', () => {
    expect(getImportanceColor('low')).toBe('text-muted-foreground');
  });

  it('covers all four ImportanceLevel values', () => {
    const levels: ImportanceLevel[] = ['low', 'medium', 'high', 'critical'];
    for (const level of levels) {
      const color = getImportanceColor(level);
      expect(typeof color).toBe('string');
      expect(color.length).toBeGreaterThan(0);
    }
  });

  it('each level maps to a distinct color class', () => {
    const colors = [
      getImportanceColor('low'),
      getImportanceColor('medium'),
      getImportanceColor('high'),
      getImportanceColor('critical'),
    ];
    const unique = new Set(colors);
    expect(unique.size).toBe(4);
  });
});

// ============================================================
// Round-trip: getImportanceLevel -> getImportanceColor
// ============================================================

describe('getImportanceLevel + getImportanceColor round-trip', () => {
  it('score 0.0 resolves to "text-muted-foreground"', () => {
    expect(getImportanceColor(getImportanceLevel(0.0))).toBe('text-muted-foreground');
  });

  it('score 0.5 resolves to "text-yellow-500"', () => {
    expect(getImportanceColor(getImportanceLevel(0.5))).toBe('text-yellow-500');
  });

  it('score 0.7 resolves to "text-orange-500"', () => {
    expect(getImportanceColor(getImportanceLevel(0.7))).toBe('text-orange-500');
  });

  it('score 1.0 resolves to "text-red-500"', () => {
    expect(getImportanceColor(getImportanceLevel(1.0))).toBe('text-red-500');
  });
});
