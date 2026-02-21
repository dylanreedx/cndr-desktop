<script lang="ts">
  import { formatDistanceToNow } from 'date-fns';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { Card, CardContent } from '$lib/components/ui/card/index.js';
  import { getImportanceLevel, getImportanceColor } from '$lib/knowledge/importance.js';
  import { openMemoryDialog } from '$lib/stores/memory-dialog.svelte.js';
  import { importanceDotClass, memoryTypeLabel } from './memories-logic.js';
  import type { AggregatedMemory, MemorySearchResult } from '$lib/backend/types.js';

  // ===================
  // Props
  // ===================

  let { memory }: { memory: AggregatedMemory | MemorySearchResult } = $props();

  // ===================
  // Derived display values
  // ===================

  const importanceLevel = $derived(getImportanceLevel(memory._effectiveImportance));
  const importanceColor = $derived(getImportanceColor(importanceLevel));
  const dotClass = $derived(importanceDotClass(importanceLevel));

  // Tags: up to 5 shown with overflow count
  const visibleTags = $derived(memory._parsedTags.slice(0, 5));
  const hiddenTagCount = $derived(Math.max(0, memory._parsedTags.length - 5));

  // Relative time from Unix seconds
  const relativeTime = $derived((): string => {
    const ts = memory.created_at;
    if (!ts) return '';
    return formatDistanceToNow(new Date(ts * 1000), { addSuffix: true });
  });

  // Type-narrow to check if the memory is a search result with rank info
  const searchResult = $derived((): MemorySearchResult | null => {
    if ('_rank' in memory && '_searchMethod' in memory) {
      return memory as MemorySearchResult;
    }
    return null;
  });
</script>

<Card
  class="cursor-pointer transition-colors hover:bg-accent/50"
  onclick={() => openMemoryDialog(memory._id)}
>
  <CardContent class="p-4">
    <!-- Header row: importance dot + score, name, type badge -->
    <div class="mb-2 flex items-start gap-2">
      <!-- Importance dot -->
      <div class="mt-1.5 h-2 w-2 shrink-0 rounded-full {dotClass}"></div>

      <!-- Name + importance score -->
      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-2">
          <span class="truncate text-sm font-medium leading-snug">{memory.name}</span>
          <span class="shrink-0 text-xs {importanceColor} tabular-nums">
            {memory._effectiveImportance.toFixed(2)}
          </span>
        </div>
      </div>

      <!-- Memory type badge -->
      <Badge variant="outline" class="shrink-0 text-xs">
        {memoryTypeLabel(memory.memory_type)}
      </Badge>
    </div>

    <!-- Content preview -->
    <p class="mb-2 line-clamp-3 text-xs leading-relaxed text-muted-foreground">
      {memory.content}
    </p>

    <!-- Tags -->
    {#if visibleTags.length > 0}
      <div class="mb-2 flex flex-wrap gap-1">
        {#each visibleTags as tag (tag)}
          <span class="rounded bg-muted px-1.5 py-0.5 text-xs text-muted-foreground">
            {tag}
          </span>
        {/each}
        {#if hiddenTagCount > 0}
          <span class="rounded bg-muted px-1.5 py-0.5 text-xs text-muted-foreground">
            +{hiddenTagCount}
          </span>
        {/if}
      </div>
    {/if}

    <!-- Footer row: access count + search method badge + relative time -->
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <!-- Access count -->
        <span class="text-xs text-muted-foreground">
          {memory.access_count} access{memory.access_count !== 1 ? 'es' : ''}
        </span>

        <!-- Search result badge (rank + method) -->
        {#if searchResult()}
          <Badge variant="secondary" class="text-xs">
            {searchResult()!._searchMethod} · #{searchResult()!._rank.toFixed(4)}
          </Badge>
        {/if}
      </div>

      <!-- Relative time -->
      {#if relativeTime()}
        <span class="shrink-0 text-xs text-muted-foreground">{relativeTime()}</span>
      {/if}
    </div>
  </CardContent>
</Card>
