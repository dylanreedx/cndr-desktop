<script lang="ts">
  import { createMemoriesQuery, createMemorySearchQuery } from '$lib/query/hooks.js';
  import { Input } from '$lib/components/ui/input/index.js';
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from '$lib/components/ui/select/index.js';
  import MemoryCard from './MemoryCard.svelte';
  import MemoryDetailDialog from './MemoryDetailDialog.svelte';
  import {
    SEARCH_DEBOUNCE_MS,
    ALL_MEMORY_TYPES,
    MEMORY_TYPE_LABELS,
    buildBrowseFilters,
    buildSearchFilters,
    isSearchMode,
  } from './memories-logic.js';

  // ===================
  // State
  // ===================

  let memoryTypeFilter = $state('');
  let searchInput = $state('');
  let debouncedSearch = $state('');

  // ===================
  // Debounce search input → debouncedSearch
  // ===================

  $effect(() => {
    const value = searchInput;
    const timer = setTimeout(() => {
      debouncedSearch = value;
    }, SEARCH_DEBOUNCE_MS);
    return () => clearTimeout(timer);
  });

  // ===================
  // Derived mode flag
  // ===================

  const inSearchMode = $derived(isSearchMode(debouncedSearch));

  // ===================
  // Browse query (getter-property pattern for reactivity)
  // ===================

  const browseFilters = $derived(buildBrowseFilters({ memoryType: memoryTypeFilter }));

  const memoriesQuery = createMemoriesQuery({
    get memoryType() {
      return browseFilters.memoryType;
    },
    get limit() {
      return browseFilters.limit;
    },
  });

  // ===================
  // Search query (getter-property pattern for reactivity)
  // ===================

  const searchFilters = $derived(buildSearchFilters(debouncedSearch));

  const searchQuery = createMemorySearchQuery({
    get query() {
      return searchFilters.query;
    },
    get limit() {
      return searchFilters.limit;
    },
  });

  // ===================
  // Active query data (switch between browse / search)
  // ===================

  const isLoading = $derived(inSearchMode ? searchQuery.isPending : memoriesQuery.isPending);
  const isError = $derived(inSearchMode ? searchQuery.isError : memoriesQuery.isError);
  const errorMessage = $derived(inSearchMode ? searchQuery.error : memoriesQuery.error);
  const memories = $derived(inSearchMode ? (searchQuery.data ?? []) : (memoriesQuery.data ?? []));
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl">
    <h1 class="mb-6 text-2xl font-semibold tracking-tight">Memories</h1>

    <!-- Filter bar -->
    <div class="mb-4 flex flex-wrap items-center gap-3">
      <!-- Memory type filter -->
      <Select
        type="single"
        value={memoryTypeFilter || undefined}
        onValueChange={(v: string) => {
          memoryTypeFilter = v ?? '';
        }}
      >
        <SelectTrigger class="w-44">
          {memoryTypeFilter
            ? (MEMORY_TYPE_LABELS[memoryTypeFilter] ?? memoryTypeFilter)
            : 'All types'}
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="">All types</SelectItem>
          {#each ALL_MEMORY_TYPES as type (type)}
            <SelectItem value={type}>{MEMORY_TYPE_LABELS[type]}</SelectItem>
          {/each}
        </SelectContent>
      </Select>

      <!-- Search input -->
      <Input
        type="search"
        placeholder="Search memories..."
        class="w-64"
        bind:value={searchInput}
      />

      <!-- Search mode indicator -->
      {#if inSearchMode}
        <span class="text-xs text-muted-foreground">
          Searching for "{debouncedSearch}"
        </span>
      {/if}
    </div>

    {#if isLoading}
      <!-- Skeleton state: 9 cards -->
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {#each { length: 9 } as _}
          <div class="animate-pulse rounded-lg border bg-card p-4">
            <div class="mb-2 flex items-start gap-2">
              <div class="mt-1.5 h-2 w-2 rounded-full bg-muted"></div>
              <div class="flex-1 space-y-1">
                <div class="h-4 w-3/4 rounded bg-muted"></div>
              </div>
              <div class="h-5 w-20 rounded bg-muted"></div>
            </div>
            <div class="mb-2 space-y-1.5">
              <div class="h-3 w-full rounded bg-muted"></div>
              <div class="h-3 w-5/6 rounded bg-muted"></div>
              <div class="h-3 w-4/6 rounded bg-muted"></div>
            </div>
            <div class="flex gap-1">
              <div class="h-4 w-12 rounded bg-muted"></div>
              <div class="h-4 w-16 rounded bg-muted"></div>
            </div>
          </div>
        {/each}
      </div>

    {:else if isError}
      <!-- Error state -->
      <p class="text-destructive">Error loading memories: {errorMessage}</p>

    {:else if memories.length === 0}
      <!-- Empty state -->
      <div class="flex min-h-48 items-center justify-center text-muted-foreground">
        {#if inSearchMode}
          No memories found for "{debouncedSearch}"
        {:else if memoryTypeFilter}
          No memories of type "{MEMORY_TYPE_LABELS[memoryTypeFilter] ?? memoryTypeFilter}"
        {:else}
          No memories saved yet
        {/if}
      </div>

    {:else}
      <!-- Card grid -->
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {#each memories as memory (memory._id)}
          <MemoryCard {memory} />
        {/each}
      </div>

      <!-- Result count footer -->
      <p class="mt-4 text-center text-xs text-muted-foreground">
        {memories.length} memor{memories.length !== 1 ? 'ies' : 'y'}
        {#if inSearchMode}
          matching "{debouncedSearch}"
        {:else if memoryTypeFilter}
          of type "{MEMORY_TYPE_LABELS[memoryTypeFilter] ?? memoryTypeFilter}"
        {/if}
      </p>
    {/if}
  </div>
</div>

<MemoryDetailDialog {memories} />
