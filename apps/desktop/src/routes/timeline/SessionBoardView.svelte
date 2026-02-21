<script lang="ts">
  import type { BoardColumn } from '$lib/board/types.js';
  import FeatureCard from './FeatureCard.svelte';

  interface Props {
    columns: BoardColumn[];
  }

  const { columns }: Props = $props();
</script>

<div class="flex gap-4 overflow-x-auto pb-4">
  {#each columns as column (column.status)}
    <div class="flex w-64 shrink-0 flex-col rounded-lg border border-border bg-card">
      <!-- Column header -->
      <div class="flex items-center justify-between border-b border-border px-3 py-2.5">
        <span class="text-sm font-medium text-card-foreground">{column.title}</span>
        <span class="rounded-full bg-muted px-1.5 text-[10px] font-medium text-muted-foreground">
          {column.cards.length}
        </span>
      </div>

      <!-- Feature cards -->
      <div class="flex flex-1 flex-col gap-2 overflow-y-auto p-2">
        {#if column.cards.length === 0}
          <div class="flex items-center justify-center py-6 text-xs text-muted-foreground">
            No features
          </div>
        {:else}
          {#each column.cards as card (card.id)}
            <FeatureCard feature={card.feature} compact={false} />
          {/each}
        {/if}
      </div>
    </div>
  {/each}
</div>
