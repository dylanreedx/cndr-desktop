<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import {
    createConfigQuery,
    createAddScanPathMutation,
    createRemoveScanPathMutation,
    createUpdateThemeMutation,
    createUpdateSyncSettingsMutation,
    createDatabasesQuery,
    createCacheStatsQuery,
    createRescanDatabasesMutation,
    createClearCacheMutation,
  } from '$lib/query/hooks.js';
  import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
    CardDescription,
  } from '$lib/components/ui/card/index.js';
  import { Button } from '$lib/components/ui/button/index.js';
  import { Input } from '$lib/components/ui/input/index.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from '$lib/components/ui/select/index.js';
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from '$lib/components/ui/table/index.js';
  import type { Theme, UpdateSyncSettingsArgs } from '$lib/backend/types.js';

  // Queries
  const configQuery = createConfigQuery();
  const databasesQuery = createDatabasesQuery();
  const cacheStatsQuery = createCacheStatsQuery();

  // Mutations
  const addScanPath = createAddScanPathMutation();
  const removeScanPath = createRemoveScanPathMutation();
  const updateTheme = createUpdateThemeMutation();
  const updateSyncSettings = createUpdateSyncSettingsMutation();
  const rescanDatabases = createRescanDatabasesMutation();
  const clearCache = createClearCacheMutation();

  // --- Section 1: Scan Paths ---
  let scanPathsError = $state<string | null>(null);

  async function addPaths() {
    scanPathsError = null;
    const result = await open({ directory: true, multiple: true });
    if (result === null) return;
    const picked = Array.isArray(result) ? result : [result];
    const existing = configQuery.data?.scanPaths ?? [];
    const newPaths = picked.filter((p) => !existing.includes(p));
    for (const path of newPaths) {
      try {
        await addScanPath.mutateAsync(path);
      } catch (err) {
        scanPathsError = typeof err === 'string' ? err : String(err);
        return;
      }
    }
  }

  async function removePathHandler(path: string) {
    scanPathsError = null;
    try {
      await removeScanPath.mutateAsync(path);
    } catch (err) {
      scanPathsError = typeof err === 'string' ? err : String(err);
    }
  }

  // --- Section 2: Appearance (Theme) ---
  async function handleThemeChange(value: string) {
    if (!value) return;
    try {
      await updateTheme.mutateAsync(value as Theme);
    } catch {
      // error silently ignored — theme is cosmetic
    }
  }

  // --- Section 3: Sync Settings ---
  let syncDraft = $state({
    defaultInterval: 30,
    liveInterval: 5,
    cacheTtl: 300,
  });
  let syncDraftLoaded = $state(false);
  let syncError = $state<string | null>(null);

  $effect(() => {
    const sync = configQuery.data?.sync;
    if (sync && !syncDraftLoaded) {
      syncDraft = {
        defaultInterval: sync.defaultInterval,
        liveInterval: sync.liveInterval,
        cacheTtl: sync.cacheTTL,
      };
      syncDraftLoaded = true;
    }
  });

  async function saveSyncSettings() {
    syncError = null;
    const args: UpdateSyncSettingsArgs = {
      defaultInterval: syncDraft.defaultInterval,
      liveInterval: syncDraft.liveInterval,
      cacheTtl: syncDraft.cacheTtl,
    };
    try {
      await updateSyncSettings.mutateAsync(args);
    } catch (err) {
      syncError = typeof err === 'string' ? err : String(err);
    }
  }

  // --- Section 4: Databases ---
  let databasesError = $state<string | null>(null);

  async function handleRescan() {
    databasesError = null;
    try {
      await rescanDatabases.mutateAsync();
    } catch (err) {
      databasesError = typeof err === 'string' ? err : String(err);
    }
  }

  async function handleClearCache() {
    databasesError = null;
    try {
      await clearCache.mutateAsync();
    } catch (err) {
      databasesError = typeof err === 'string' ? err : String(err);
    }
  }

  function truncatePath(path: string, maxLen = 48): string {
    if (path.length <= maxLen) return path;
    const half = Math.floor((maxLen - 3) / 2);
    return path.slice(0, half) + '...' + path.slice(path.length - half);
  }
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-2xl space-y-6">
    <h1 class="text-2xl font-semibold tracking-tight">Settings</h1>

    <!-- ===== Section 1: Scan Paths ===== -->
    <Card>
      <CardHeader>
        <CardTitle>Scan Paths</CardTitle>
        <CardDescription>
          Directories Conductor scans for <code class="text-xs">.conductor/db.sqlite</code> files.
        </CardDescription>
      </CardHeader>
      <CardContent class="space-y-3">
        {#if scanPathsError}
          <p class="rounded-md bg-destructive/10 p-3 text-sm text-destructive">{scanPathsError}</p>
        {/if}

        {#if configQuery.isPending}
          <div class="space-y-2">
            {#each { length: 3 } as _}
              <div class="h-10 animate-pulse rounded-md bg-muted"></div>
            {/each}
          </div>
        {:else if configQuery.isError}
          <p class="text-sm text-destructive">Error loading config: {configQuery.error}</p>
        {:else if !configQuery.data || configQuery.data.scanPaths.length === 0}
          <p class="text-sm text-muted-foreground">No scan paths configured.</p>
        {:else}
          <ul class="space-y-2">
            {#each configQuery.data.scanPaths as path (path)}
              <li class="flex items-center justify-between rounded-md border px-3 py-2">
                <span class="truncate text-sm font-mono text-foreground">{path}</span>
                <Button
                  variant="ghost"
                  size="sm"
                  onclick={() => removePathHandler(path)}
                  disabled={removeScanPath.isPending}
                  class="ml-3 shrink-0 text-muted-foreground hover:text-destructive"
                >
                  Remove
                </Button>
              </li>
            {/each}
          </ul>
        {/if}

        <Button
          variant="outline"
          onclick={addPaths}
          disabled={addScanPath.isPending}
          class="w-full"
        >
          {addScanPath.isPending ? 'Adding...' : 'Add directories'}
        </Button>
      </CardContent>
    </Card>

    <!-- ===== Section 2: Appearance ===== -->
    <Card>
      <CardHeader>
        <CardTitle>Appearance</CardTitle>
        <CardDescription>Choose the UI theme for Conductor Desktop.</CardDescription>
      </CardHeader>
      <CardContent>
        <div class="flex items-center justify-between">
          <span class="text-sm font-medium">Theme</span>
          <Select
            type="single"
            value={configQuery.data?.theme ?? 'system'}
            onValueChange={(v: string) => handleThemeChange(v)}
          >
            <SelectTrigger class="w-36">
              {configQuery.data?.theme ?? 'system'}
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="light">Light</SelectItem>
              <SelectItem value="dark">Dark</SelectItem>
              <SelectItem value="system">System</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </CardContent>
    </Card>

    <!-- ===== Section 3: Sync Settings ===== -->
    <Card>
      <CardHeader>
        <CardTitle>Sync Settings</CardTitle>
        <CardDescription>Configure polling intervals and cache TTL (in seconds).</CardDescription>
      </CardHeader>
      <CardContent class="space-y-4">
        {#if syncError}
          <p class="rounded-md bg-destructive/10 p-3 text-sm text-destructive">{syncError}</p>
        {/if}

        <div class="grid grid-cols-3 gap-4">
          <div class="space-y-1.5">
            <label for="sync-default-interval" class="text-sm font-medium">
              Default interval
            </label>
            <Input
              id="sync-default-interval"
              type="number"
              min={1}
              bind:value={syncDraft.defaultInterval}
            />
            <p class="text-xs text-muted-foreground">seconds</p>
          </div>
          <div class="space-y-1.5">
            <label for="sync-live-interval" class="text-sm font-medium">
              Live interval
            </label>
            <Input
              id="sync-live-interval"
              type="number"
              min={1}
              bind:value={syncDraft.liveInterval}
            />
            <p class="text-xs text-muted-foreground">seconds</p>
          </div>
          <div class="space-y-1.5">
            <label for="sync-cache-ttl" class="text-sm font-medium">
              Cache TTL
            </label>
            <Input
              id="sync-cache-ttl"
              type="number"
              min={1}
              bind:value={syncDraft.cacheTtl}
            />
            <p class="text-xs text-muted-foreground">seconds</p>
          </div>
        </div>

        <Button
          onclick={saveSyncSettings}
          disabled={updateSyncSettings.isPending}
          class="w-full"
        >
          {updateSyncSettings.isPending ? 'Saving...' : 'Save sync settings'}
        </Button>
      </CardContent>
    </Card>

    <!-- ===== Section 4: Databases ===== -->
    <Card>
      <CardHeader>
        <div class="flex items-start justify-between">
          <div>
            <CardTitle>Databases</CardTitle>
            <CardDescription>Connected Conductor database files.</CardDescription>
          </div>
          <div class="flex shrink-0 gap-2">
            <Button
              variant="outline"
              size="sm"
              onclick={handleClearCache}
              disabled={clearCache.isPending}
            >
              {clearCache.isPending ? 'Clearing...' : 'Clear cache'}
            </Button>
            <Button
              size="sm"
              onclick={handleRescan}
              disabled={rescanDatabases.isPending}
            >
              {rescanDatabases.isPending ? 'Scanning...' : 'Rescan'}
            </Button>
          </div>
        </div>
      </CardHeader>
      <CardContent class="space-y-4">
        {#if databasesError}
          <p class="rounded-md bg-destructive/10 p-3 text-sm text-destructive">{databasesError}</p>
        {/if}

        {#if databasesQuery.isPending}
          <div class="space-y-2">
            {#each { length: 3 } as _}
              <div class="h-10 animate-pulse rounded-md bg-muted"></div>
            {/each}
          </div>
        {:else if databasesQuery.isError}
          <p class="text-sm text-destructive">Error loading databases: {databasesQuery.error}</p>
        {:else if !databasesQuery.data || databasesQuery.data.length === 0}
          <p class="text-sm text-muted-foreground">
            No databases found. Try rescanning your configured paths.
          </p>
        {:else}
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Alias</TableHead>
                <TableHead>Path</TableHead>
                <TableHead class="text-right">Projects</TableHead>
                <TableHead>Status</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {#each databasesQuery.data as db (db.path)}
                <TableRow>
                  <TableCell class="font-medium">{db.alias}</TableCell>
                  <TableCell>
                    <span class="font-mono text-xs text-muted-foreground" title={db.path}>
                      {truncatePath(db.path)}
                    </span>
                  </TableCell>
                  <TableCell class="text-right tabular-nums">{db.projectCount}</TableCell>
                  <TableCell>
                    {#if db.isValid}
                      <Badge variant="secondary">Valid</Badge>
                    {:else}
                      <Badge variant="destructive">Invalid</Badge>
                    {/if}
                  </TableCell>
                </TableRow>
              {/each}
            </TableBody>
          </Table>
        {/if}

        <!-- Cache stats row -->
        {#if cacheStatsQuery.data}
          {#snippet cacheRow(stats: typeof cacheStatsQuery.data)}
            {#if stats}
              <div class="rounded-md border bg-muted/30 px-4 py-3">
                <p class="mb-2 text-xs font-medium uppercase tracking-wide text-muted-foreground">
                  Cache stats
                </p>
                <div class="grid grid-cols-4 gap-4 text-sm">
                  <div>
                    <p class="tabular-nums font-medium">{stats.size}</p>
                    <p class="text-xs text-muted-foreground">entries</p>
                  </div>
                  <div>
                    <p class="tabular-nums font-medium">{stats.hits}</p>
                    <p class="text-xs text-muted-foreground">hits</p>
                  </div>
                  <div>
                    <p class="tabular-nums font-medium">{stats.misses}</p>
                    <p class="text-xs text-muted-foreground">misses</p>
                  </div>
                  <div>
                    <p class="tabular-nums font-medium">
                      {(stats.hitRate * 100).toFixed(1)}%
                    </p>
                    <p class="text-xs text-muted-foreground">hit rate</p>
                  </div>
                </div>
              </div>
            {/if}
          {/snippet}
          {@render cacheRow(cacheStatsQuery.data)}
        {/if}
      </CardContent>
    </Card>
  </div>
</div>
