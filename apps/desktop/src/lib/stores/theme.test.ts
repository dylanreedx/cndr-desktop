import { describe, it, expect, beforeEach, vi } from 'vitest';

// We run in a node environment, so we need to mock DOM globals before importing
// the module under test. The module uses module-level state (mediaQuery /
// mediaListener), so we re-import it fresh for each test via a dynamic import
// inside beforeEach wouldn't help — instead we just reset state by calling
// applyTheme('dark') then 'light' to clear listeners.  The cleanupTheme export
// is the canonical way to reset state.

// -----------------------------------------------------------------------
// DOM mock helpers
// -----------------------------------------------------------------------

type Listener = (e: MediaQueryListEvent) => void;

function makeMockMediaQuery(matches: boolean) {
  let _matches = matches;
  const listeners: Listener[] = [];

  const mq = {
    get matches() {
      return _matches;
    },
    addEventListener: vi.fn((_type: string, listener: Listener) => {
      listeners.push(listener);
    }),
    removeEventListener: vi.fn((_type: string, listener: Listener) => {
      const idx = listeners.indexOf(listener);
      if (idx !== -1) listeners.splice(idx, 1);
    }),
    // Helper to simulate a system preference change
    _fire(newMatches: boolean) {
      _matches = newMatches;
      const event = { matches: newMatches } as MediaQueryListEvent;
      listeners.forEach((l) => l(event));
    },
    _listenerCount() {
      return listeners.length;
    },
  };
  return mq;
}

type MockMQ = ReturnType<typeof makeMockMediaQuery>;

let mockMQ: MockMQ;
const classList = new Set<string>();

function setupDOMGlobals(systemDark: boolean) {
  mockMQ = makeMockMediaQuery(systemDark);

  (global as Record<string, unknown>).window = {
    matchMedia: vi.fn(() => mockMQ),
  };

  classList.clear();
  (global as Record<string, unknown>).document = {
    documentElement: {
      classList: {
        add: vi.fn((cls: string) => classList.add(cls)),
        remove: vi.fn((cls: string) => classList.delete(cls)),
        contains: (cls: string) => classList.has(cls),
      },
    },
  };
}

// -----------------------------------------------------------------------
// Import module under test AFTER setting up globals
// We use a factory to re-import fresh module state between describe blocks.
// Because vitest caches modules we instead call cleanupTheme() between tests.
// -----------------------------------------------------------------------

import { applyTheme, cleanupTheme } from './theme.svelte.js';

describe('applyTheme', () => {
  beforeEach(() => {
    setupDOMGlobals(false);
    // Clean up any lingering system listener from a previous test
    cleanupTheme();
    classList.clear();
  });

  // ------------------------------------------------------------------
  // dark
  // ------------------------------------------------------------------
  describe("applyTheme('dark')", () => {
    it('adds the .dark class to documentElement', () => {
      applyTheme('dark');
      expect(classList.has('dark')).toBe(true);
    });

    it('does not register a matchMedia listener', () => {
      applyTheme('dark');
      expect((window as unknown as { matchMedia: ReturnType<typeof vi.fn> }).matchMedia).not.toHaveBeenCalled();
    });
  });

  // ------------------------------------------------------------------
  // light
  // ------------------------------------------------------------------
  describe("applyTheme('light')", () => {
    it('removes the .dark class from documentElement', () => {
      // Pre-add the class so we can verify removal
      classList.add('dark');
      applyTheme('light');
      expect(classList.has('dark')).toBe(false);
    });

    it('does not add .dark when it was not already present', () => {
      applyTheme('light');
      expect(classList.has('dark')).toBe(false);
    });
  });

  // ------------------------------------------------------------------
  // system — dark preference
  // ------------------------------------------------------------------
  describe("applyTheme('system') with dark preference", () => {
    beforeEach(() => {
      setupDOMGlobals(true); // system prefers dark
      cleanupTheme();
      classList.clear();
    });

    it('adds .dark class when system prefers dark', () => {
      applyTheme('system');
      expect(classList.has('dark')).toBe(true);
    });

    it('registers a change listener on matchMedia', () => {
      applyTheme('system');
      expect(mockMQ.addEventListener).toHaveBeenCalledWith('change', expect.any(Function));
    });

    it('removes .dark when system changes to light', () => {
      applyTheme('system');
      expect(classList.has('dark')).toBe(true);
      mockMQ._fire(false);
      expect(classList.has('dark')).toBe(false);
    });

    it('keeps .dark when system fires dark again', () => {
      applyTheme('system');
      mockMQ._fire(true);
      expect(classList.has('dark')).toBe(true);
    });
  });

  // ------------------------------------------------------------------
  // system — light preference
  // ------------------------------------------------------------------
  describe("applyTheme('system') with light preference", () => {
    beforeEach(() => {
      setupDOMGlobals(false); // system prefers light
      cleanupTheme();
      classList.clear();
    });

    it('does not add .dark class when system prefers light', () => {
      applyTheme('system');
      expect(classList.has('dark')).toBe(false);
    });

    it('adds .dark when system changes to dark', () => {
      applyTheme('system');
      mockMQ._fire(true);
      expect(classList.has('dark')).toBe(true);
    });
  });

  // ------------------------------------------------------------------
  // Switching from system to dark cleans up listener
  // ------------------------------------------------------------------
  describe('switching from system to dark', () => {
    it('removes the matchMedia listener when switching to dark', () => {
      setupDOMGlobals(false);
      cleanupTheme();
      classList.clear();

      applyTheme('system');
      expect(mockMQ.addEventListener).toHaveBeenCalledTimes(1);
      expect(mockMQ._listenerCount()).toBe(1);

      applyTheme('dark');
      // Listener must have been removed
      expect(mockMQ.removeEventListener).toHaveBeenCalledWith('change', expect.any(Function));
      expect(mockMQ._listenerCount()).toBe(0);
    });

    it('subsequent system changes no longer affect classList after switching to dark', () => {
      setupDOMGlobals(false);
      cleanupTheme();
      classList.clear();

      applyTheme('system');
      applyTheme('dark'); // detaches listener; also sets dark=true
      expect(classList.has('dark')).toBe(true);

      // Firing a system-change event should have no effect
      mockMQ._fire(false);
      expect(classList.has('dark')).toBe(true);
    });
  });

  // ------------------------------------------------------------------
  // Switching from system to light cleans up listener
  // ------------------------------------------------------------------
  describe('switching from system to light', () => {
    it('removes the matchMedia listener when switching to light', () => {
      setupDOMGlobals(true);
      cleanupTheme();
      classList.clear();

      applyTheme('system');
      applyTheme('light');

      expect(mockMQ.removeEventListener).toHaveBeenCalledWith('change', expect.any(Function));
      expect(mockMQ._listenerCount()).toBe(0);
    });
  });
});

// ------------------------------------------------------------------
// cleanupTheme
// ------------------------------------------------------------------
describe('cleanupTheme', () => {
  beforeEach(() => {
    setupDOMGlobals(true);
    classList.clear();
  });

  it('removes the matchMedia listener registered by applyTheme("system")', () => {
    applyTheme('system');
    expect(mockMQ._listenerCount()).toBe(1);

    cleanupTheme();
    expect(mockMQ.removeEventListener).toHaveBeenCalledWith('change', expect.any(Function));
    expect(mockMQ._listenerCount()).toBe(0);
  });

  it('is a no-op when no system listener is active', () => {
    applyTheme('dark');
    // Should not throw
    expect(() => cleanupTheme()).not.toThrow();
  });

  it('calling cleanupTheme twice does not throw', () => {
    applyTheme('system');
    cleanupTheme();
    expect(() => cleanupTheme()).not.toThrow();
  });

  it('after cleanupTheme, system changes no longer affect classList', () => {
    applyTheme('system');
    cleanupTheme();

    mockMQ._fire(false);
    // classList should still reflect the state at cleanup time (dark=true, set by applyTheme)
    expect(classList.has('dark')).toBe(true);
  });
});
