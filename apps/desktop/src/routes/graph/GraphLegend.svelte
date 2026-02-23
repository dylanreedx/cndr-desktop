<script lang="ts">
  import { Panel } from '@xyflow/svelte';
  import { RELATION_LABELS, RELATION_COLORS } from './graph-logic.js';

  interface Props {
    activeRelations: string[];
  }

  let { activeRelations }: Props = $props();
</script>

{#if activeRelations.length > 0}
  <Panel position="bottom-left">
    <div class="rounded-lg border bg-card px-3 py-2 shadow-sm">
      <p class="mb-1.5 text-[10px] font-semibold uppercase tracking-wide text-muted-foreground">
        Edge types
      </p>
      <div class="flex flex-col gap-1">
        {#each activeRelations as relation (relation)}
          <div class="flex items-center gap-2">
            <span
              class="h-2 w-4 rounded-full"
              style="background-color: {RELATION_COLORS[relation] ?? '#6b7280'};"
            ></span>
            <span class="text-[11px] text-card-foreground">
              {RELATION_LABELS[relation] ?? relation}
            </span>
          </div>
        {/each}
      </div>
    </div>
  </Panel>
{/if}
