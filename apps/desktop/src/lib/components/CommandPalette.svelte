<script lang="ts">
  import { goto } from '$app/navigation';
  import * as Command from '$lib/components/ui/command/index.js';
  import {
    isCommandPaletteOpen,
    setCommandPaletteOpen,
    getCommandPaletteSearch,
    setCommandPaletteSearch,
  } from '$lib/stores/command-palette.svelte.js';
  import { createGlobalSearchQuery } from '$lib/query/hooks.js';
  import type { GlobalSearchResult } from '$lib/backend/types.js';

  // Debounce: track the raw input value separately from the debounced query value
  let inputValue = $state('');
  let debouncedQuery = $state('');
  let debounceTimer: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    // Sync store search to input when palette opens
    if (isCommandPaletteOpen()) {
      inputValue = getCommandPaletteSearch();
    }
  });

  $effect(() => {
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      debouncedQuery = inputValue;
      setCommandPaletteSearch(inputValue);
    }, 300);
    return () => clearTimeout(debounceTimer);
  });

  const searchQuery = createGlobalSearchQuery({ query: debouncedQuery });

  // Group results by _entityKind
  const groupedResults = $derived.by(() => {
    const results = searchQuery.data ?? [];
    const groups: Record<string, GlobalSearchResult[]> = {};
    for (const result of results) {
      if (!groups[result._entityKind]) {
        groups[result._entityKind] = [];
      }
      groups[result._entityKind].push(result);
    }
    return groups;
  });

  const entityKindOrder = ['project', 'feature', 'session', 'memory', 'error'];

  const sortedKinds = $derived.by(() => {
    const kinds = Object.keys(groupedResults);
    return [
      ...entityKindOrder.filter((k) => kinds.includes(k)),
      ...kinds.filter((k) => !entityKindOrder.includes(k)),
    ];
  });

  function labelForKind(kind: string): string {
    const labels: Record<string, string> = {
      project: 'Projects',
      feature: 'Features',
      session: 'Sessions',
      memory: 'Memories',
      error: 'Errors',
    };
    return labels[kind] ?? kind.charAt(0).toUpperCase() + kind.slice(1);
  }

  function routeForResult(result: GlobalSearchResult): string {
    switch (result._entityKind) {
      case 'project':
        return `/projects/${encodeURIComponent(result._id)}`;
      case 'feature':
        return `/features/${encodeURIComponent(result._id)}`;
      case 'session':
        return `/projects`; // sessions shown in project context
      case 'memory':
        return `/memories/${encodeURIComponent(result._id)}`;
      case 'error':
        return `/quality`;
      default:
        return '/';
    }
  }

  function displayLabel(result: GlobalSearchResult): string {
    // Only use underscore-prefixed metadata fields — entity is unknown
    return result._id;
  }

  function handleSelect(result: GlobalSearchResult) {
    setCommandPaletteOpen(false);
    inputValue = '';
    debouncedQuery = '';
    goto(routeForResult(result));
  }

  function handleOpenChange(value: boolean) {
    setCommandPaletteOpen(value);
    if (!value) {
      inputValue = '';
      debouncedQuery = '';
    }
  }

  const open = $derived(isCommandPaletteOpen());
  const hasResults = $derived((searchQuery.data?.length ?? 0) > 0);
  const showEmpty = $derived(debouncedQuery.length > 0 && !searchQuery.isLoading && !hasResults);
</script>

<Command.Dialog
  {open}
  onOpenChange={handleOpenChange}
  title="Global Search"
  description="Search across projects, features, sessions, memories, and errors"
>
  <Command.Input
    bind:value={inputValue}
    placeholder="Search everything..."
    autofocus
  />
  <Command.List>
    {#if searchQuery.isLoading && debouncedQuery.length > 0}
      <Command.Loading>Searching...</Command.Loading>
    {/if}

    {#if showEmpty}
      <Command.Empty>No results for "{debouncedQuery}"</Command.Empty>
    {/if}

    {#if debouncedQuery.length === 0}
      <Command.Empty>Start typing to search...</Command.Empty>
    {/if}

    {#each sortedKinds as kind (kind)}
      {@const items = groupedResults[kind]}
      {#if items && items.length > 0}
        <Command.Group heading={labelForKind(kind)}>
          {#each items as result (result._id + result._sourceAlias)}
            <Command.Item
              value={result._id + result._sourceAlias + result._entityKind}
              onSelect={() => handleSelect(result)}
            >
              <span class="flex flex-col gap-0.5 min-w-0">
                <span class="truncate text-sm font-medium">{displayLabel(result)}</span>
                {#if result._sourceAlias}
                  <span class="truncate text-xs text-muted-foreground">{result._sourceAlias}</span>
                {/if}
              </span>
              {#if result._rank}
                <span class="ml-auto text-xs text-muted-foreground shrink-0">
                  {Math.round(result._rank * 100)}%
                </span>
              {/if}
            </Command.Item>
          {/each}
        </Command.Group>
      {/if}
    {/each}
  </Command.List>
</Command.Dialog>
