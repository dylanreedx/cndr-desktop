<script lang="ts">
  import type { AggregatedMemory } from '$lib/backend/types.js';
  import type { MemorySearchResult } from '$lib/backend/types.js';
  import {
    Dialog,
    DialogContent,
    DialogHeader,
    DialogTitle,
  } from '$lib/components/ui/dialog/index.js';
  import {
    isMemoryDialogOpen,
    closeMemoryDialog,
    getSelectedMemoryId,
  } from '$lib/stores/memory-dialog.svelte.js';
  import { createMemoryAssociationsQuery } from '$lib/query/hooks.js';
  import { RELATION_LABELS, RELATION_COLORS, MEMORY_TYPE_LABELS } from '../graph/graph-logic.js';
  import { getImportanceLevel, getImportanceColor } from '$lib/knowledge/importance.js';

  interface Props {
    memories: (AggregatedMemory | MemorySearchResult)[];
  }

  let { memories }: Props = $props();

  const open = $derived(isMemoryDialogOpen());
  const selectedId = $derived(getSelectedMemoryId());

  const memory = $derived(
    selectedId ? (memories as AggregatedMemory[]).find((m) => m._id === selectedId) ?? null : null
  );

  const associationsQuery = createMemoryAssociationsQuery({
    get memoryId() {
      return selectedId;
    },
  });

  const associations = $derived(associationsQuery.data ?? []);

  // Group associations by relation type
  const associationsByRelation = $derived(() => {
    const groups: Record<string, typeof associations> = {};
    for (const assoc of associations) {
      const rel = assoc.relation ?? 'related_to';
      if (!groups[rel]) groups[rel] = [];
      groups[rel].push(assoc);
    }
    return groups;
  });

  const importanceLevel = $derived(memory ? getImportanceLevel(memory._effectiveImportance) : null);
  const importanceColorClass = $derived(importanceLevel ? getImportanceColor(importanceLevel) : '');
  const importancePercent = $derived(memory ? Math.round(memory._effectiveImportance * 100) : 0);
  const parsedTags = $derived(memory?._parsedTags ?? []);
  const typeLabel = $derived(memory ? (MEMORY_TYPE_LABELS[memory.memory_type] ?? memory.memory_type) : '');
  const createdDate = $derived(memory ? new Date(memory.created_at * 1000).toLocaleDateString() : '');

  function resolveTargetName(targetMemoryId: string): string {
    const found = (memories as AggregatedMemory[]).find((m) => m._id === targetMemoryId);
    return found?.name ?? targetMemoryId;
  }

  function handleOpenChange(value: boolean) {
    if (!value) closeMemoryDialog();
  }
</script>

<Dialog {open} onOpenChange={handleOpenChange}>
  <DialogContent class="max-w-2xl max-h-[80vh] flex flex-col">
    <DialogHeader>
      <DialogTitle class="truncate pr-6">
        {#if memory}
          {memory.name}
        {:else}
          Memory Detail
        {/if}
      </DialogTitle>
    </DialogHeader>

    {#if !selectedId}
      <p class="text-sm text-muted-foreground">No memory selected.</p>
    {:else if !memory}
      <p class="text-sm text-muted-foreground">Memory not found.</p>
    {:else}
      <div class="flex-1 overflow-y-auto space-y-4 pr-1">
        <!-- Meta row -->
        <div class="flex flex-wrap items-center gap-3">
          <span class="rounded-full bg-muted px-2.5 py-0.5 text-xs font-medium text-muted-foreground">
            {typeLabel}
          </span>
          <span class="text-xs font-semibold {importanceColorClass}">
            {importancePercent}% importance
          </span>
          <span class="text-xs text-muted-foreground">·</span>
          <span class="text-xs text-muted-foreground">
            Accessed {memory.access_count}×
          </span>
          <span class="text-xs text-muted-foreground">·</span>
          <span class="text-xs text-muted-foreground">Created {createdDate}</span>
        </div>

        <!-- Content -->
        <div class="rounded-lg border bg-muted/30 p-3">
          <p class="whitespace-pre-wrap text-sm leading-relaxed text-card-foreground">
            {memory.content}
          </p>
        </div>

        <!-- Tags -->
        {#if parsedTags.length > 0}
          <div>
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

        <!-- Associations -->
        <div>
          <p class="mb-2 text-[10px] font-semibold uppercase tracking-wide text-muted-foreground">Associations</p>

          {#if associationsQuery.isPending}
            <p class="text-xs text-muted-foreground">Loading associations...</p>
          {:else if associations.length === 0}
            <p class="text-xs text-muted-foreground">No associations found.</p>
          {:else}
            <div class="space-y-3">
              {#each Object.entries(associationsByRelation()) as [relation, assocs] (relation)}
                <div>
                  <p class="mb-1 text-[11px] font-medium" style="color: {RELATION_COLORS[relation] ?? '#6b7280'}">
                    {RELATION_LABELS[relation] ?? relation}
                  </p>
                  <div class="space-y-1">
                    {#each assocs as assoc (assoc._id)}
                      {@const targetId = assoc._targetMemoryId === selectedId ? assoc._sourceMemoryId : assoc._targetMemoryId}
                      <div class="flex items-center gap-2 rounded border bg-card px-2.5 py-1.5">
                        <span
                          class="inline-block h-2 w-2 shrink-0 rounded-full"
                          style="background-color: {RELATION_COLORS[relation] ?? '#6b7280'}"
                        ></span>
                        <span class="text-xs text-card-foreground truncate">
                          {resolveTargetName(targetId)}
                        </span>
                      </div>
                    {/each}
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    {/if}
  </DialogContent>
</Dialog>
