import { describe, it, expect, vi, beforeEach, type Mock } from 'vitest';
import { setupDbChangedListener } from './invalidation.js';
import { queryKeys } from './keys.js';

// =============================================================================
// Mock @tauri-apps/api/event
//
// listen() is the only export consumed by invalidation.ts.
// We capture the registered handler so tests can invoke it directly.
// listen() returns a Promise<UnlistenFn>; we resolve it with a vi.fn() spy
// so the caller can verify the returned unlisten function works.
// =============================================================================

// Mutable references updated each time listen() is called.
let capturedEvent: string | null = null;
let capturedHandler: ((event: unknown) => void) | null = null;
const mockUnlisten = vi.fn();

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(
    (event: string, handler: (event: unknown) => void): Promise<() => void> => {
      capturedEvent = event;
      capturedHandler = handler;
      return Promise.resolve(mockUnlisten);
    }
  ),
}));

// =============================================================================
// Build a minimal QueryClient mock
// =============================================================================
function makeMockQueryClient() {
  return {
    invalidateQueries: vi.fn(),
  };
}

// =============================================================================
// Import the mocked listen after vi.mock() hoisting is in effect
// =============================================================================
import { listen } from '@tauri-apps/api/event';

// =============================================================================
// Tests
// =============================================================================
describe('setupDbChangedListener', () => {
  let mockQueryClient: ReturnType<typeof makeMockQueryClient>;

  beforeEach(() => {
    mockQueryClient = makeMockQueryClient();
    capturedEvent = null;
    capturedHandler = null;
    mockUnlisten.mockClear();
    (listen as Mock).mockClear();
  });

  // ---------------------------------------------------------------------------
  // 1. Registers listener for the correct event name
  // ---------------------------------------------------------------------------
  it('calls listen() with the "conductor:db-changed" event name', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    expect(listen).toHaveBeenCalledTimes(1);
    expect(capturedEvent).toBe('conductor:db-changed');
  });

  // ---------------------------------------------------------------------------
  // 2. Returns the unlisten function provided by listen()
  // ---------------------------------------------------------------------------
  it('returns the unlisten function resolved by listen()', async () => {
    const unlisten = await setupDbChangedListener(mockQueryClient as any);

    expect(unlisten).toBe(mockUnlisten);
  });

  // ---------------------------------------------------------------------------
  // 3. Calling the returned unlisten invokes the mock
  // ---------------------------------------------------------------------------
  it('invoking the returned unlisten calls the underlying unlisten fn', async () => {
    const unlisten = await setupDbChangedListener(mockQueryClient as any);

    expect(mockUnlisten).not.toHaveBeenCalled();
    unlisten();
    expect(mockUnlisten).toHaveBeenCalledTimes(1);
  });

  // ---------------------------------------------------------------------------
  // 4. Handler calls invalidateQueries exactly 14 times
  // ---------------------------------------------------------------------------
  it('fires invalidateQueries 14 times when the handler is invoked', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    expect(capturedHandler).not.toBeNull();
    capturedHandler!({});

    expect(mockQueryClient.invalidateQueries).toHaveBeenCalledTimes(14);
  });

  // ---------------------------------------------------------------------------
  // 5–18. Each of the 14 namespace `all` keys is invalidated
  // ---------------------------------------------------------------------------
  const expectedNamespaces = [
    { label: 'projects', key: queryKeys.projects.all },
    { label: 'features', key: queryKeys.features.all },
    { label: 'sessions', key: queryKeys.sessions.all },
    { label: 'memories', key: queryKeys.memories.all },
    { label: 'memoryAssociations', key: queryKeys.memoryAssociations.all },
    { label: 'handoffs', key: queryKeys.handoffs.all },
    { label: 'commits', key: queryKeys.commits.all },
    { label: 'featureErrors', key: queryKeys.featureErrors.all },
    { label: 'qualityReflections', key: queryKeys.qualityReflections.all },
    { label: 'stats', key: queryKeys.stats.all },
    { label: 'activityFeed', key: queryKeys.activityFeed.all },
    { label: 'globalSearch', key: queryKeys.globalSearch.all },
    { label: 'databases', key: queryKeys.databases.all },
    { label: 'cacheStats', key: queryKeys.cacheStats.all },
  ] as const;

  for (const { label, key } of expectedNamespaces) {
    it(`invalidates the "${label}" namespace (key: ${JSON.stringify(key)})`, async () => {
      await setupDbChangedListener(mockQueryClient as any);

      capturedHandler!({});

      expect(mockQueryClient.invalidateQueries).toHaveBeenCalledWith({ queryKey: key });
    });
  }

  // ---------------------------------------------------------------------------
  // 19. config.all is NOT invalidated (config lives outside SQLite)
  // ---------------------------------------------------------------------------
  it('does NOT invalidate the "config" namespace', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    capturedHandler!({});

    const calls = mockQueryClient.invalidateQueries.mock.calls;
    const invalidatedKeys = calls.map((call) => (call[0] as { queryKey: readonly string[] }).queryKey);

    const configKeyInvalidated = invalidatedKeys.some(
      (k) => JSON.stringify(k) === JSON.stringify(queryKeys.config.all)
    );

    expect(configKeyInvalidated).toBe(false);
  });

  // ---------------------------------------------------------------------------
  // 20. Handler does not call invalidateQueries before it is invoked
  // ---------------------------------------------------------------------------
  it('does not call invalidateQueries before the handler fires', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    expect(mockQueryClient.invalidateQueries).not.toHaveBeenCalled();
  });

  // ---------------------------------------------------------------------------
  // 21. Multiple handler invocations each trigger 14 invalidations
  // ---------------------------------------------------------------------------
  it('calling the handler twice results in 28 total invalidateQueries calls', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    capturedHandler!({});
    capturedHandler!({});

    expect(mockQueryClient.invalidateQueries).toHaveBeenCalledTimes(28);
  });

  // ---------------------------------------------------------------------------
  // 22. Exactly 14 unique queryKey values are invalidated (no duplicates)
  // ---------------------------------------------------------------------------
  it('invalidates exactly 14 distinct queryKey values', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    capturedHandler!({});

    const calls = mockQueryClient.invalidateQueries.mock.calls;
    const serialized = calls.map((call) =>
      JSON.stringify((call[0] as { queryKey: readonly string[] }).queryKey)
    );
    const unique = new Set(serialized);

    expect(unique.size).toBe(14);
  });

  // ---------------------------------------------------------------------------
  // 23. listen() is only called once even if the listener is set up once
  // ---------------------------------------------------------------------------
  it('calls listen() exactly once per setupDbChangedListener call', async () => {
    await setupDbChangedListener(mockQueryClient as any);

    expect(listen).toHaveBeenCalledTimes(1);
  });
});
