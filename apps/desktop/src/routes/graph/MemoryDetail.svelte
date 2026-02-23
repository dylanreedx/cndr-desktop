<script lang="ts">
  import type { AggregatedMemory } from '$lib/backend/types.js';
  import { getImportanceLevel, getImportanceColor } from '$lib/knowledge/importance.js';
  import { MEMORY_TYPE_LABELS } from './graph-logic.js';

  interface Props {
    memoryId: string | null;
    memories: AggregatedMemory[];
    onclose: () => void;
  }

  let { memoryId, memories, onclose }: Props = $props();

  const memory = $derived(memoryId ? memories.find((m) => m._id === memoryId) ?? null : null);
  const importanceLevel = $derived(memory ? getImportanceLevel(memory._effectiveImportance) : null);
  const importanceColorClass = $derived(importanceLevel ? getImportanceColor(importanceLevel) : '');
  const parsedTags = $derived(memory?._parsedTags ?? []);
  const typeLabel = $derived(
    memory ? (MEMORY_TYPE_LABELS[memory.memory_type] ?? memory.memory_type) : ''
  );
  const importancePercent = $derived(
    memory ? Math.round(memory._effectiveImportance * 100) : 0
  );
  const createdDate = $derived(
    memory ? new Date(memory.created_at * 1000).toLocaleDateString() : ''
  );
</script>

{#if memory}
  <aside class="flex h-full w-80 shrink-0 flex-col border-l bg-card">
    <!-- Header -->
    <div class="flex items-start justify-between border-b px-4 py-3">
      <div class="flex-1 min-w-0">
        <p class="truncate text-sm font-semibold leading-tight text-card-foreground" title={memory.name}>
          {memory.name}
        </p>
        <p class="mt-0.5 text-xs text-muted-foreground">{typeLabel}</p>
      </div>
      <button
        type="button"
        onclick={onclose}
        class="ml-2 shrink-0 rounded p-1 text-muted-foreground transition-colors hover:bg-muted hover:text-card-foreground"
        title="Close"
        aria-label="Close detail panel"
      >
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-4">
          <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
        </svg>
      </button>
    </div>

    <!-- Meta row -->
    <div class="flex items-center gap-3 border-b px-4 py-2">
      <span class="text-xs text-muted-foreground">Importance:</span>
      <span class="text-xs font-semibold {importanceColorClass}">
        {importancePercent}%
      </span>
      <span class="text-xs text-muted-foreground">·</span>
      <span class="text-xs text-muted-foreground">Accessed {memory.access_count}×</span>
    </div>

    <!-- Content -->
    <div class="flex-1 overflow-y-auto px-4 py-3">
      <p class="whitespace-pre-wrap text-sm leading-relaxed text-card-foreground">
        {memory.content}
      </p>
    </div>

    <!-- Tags -->
    {#if parsedTags.length > 0}
      <div class="border-t px-4 py-3">
        <p class="mb-1.5 text-[10px] font-semibold uppercase tracking-wide text-muted-foreground">Tags</p>
        <div class="flex flex-wrap gap-1">
          {#each parsedTags as tag (tag)}
            <span class="rounded bg-muted px-1.5 py-0.5 text-[11px] text-muted-foreground">
              {tag}
            </span>
          {/each}
        </div>
      </div>
    {/if}

    <!-- Footer -->
    <div class="border-t px-4 py-2">
      <p class="text-[10px] text-muted-foreground">Created {createdDate}</p>
    </div>
  </aside>
{/if}
