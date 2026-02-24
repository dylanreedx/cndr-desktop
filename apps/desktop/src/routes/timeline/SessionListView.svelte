<script lang="ts">
  import type { TimelineSection } from '$lib/board/types.js';
  import type { AggregatedMemory } from '$lib/backend/types.js';
  import SessionBlockComponent from './SessionBlock.svelte';

  interface Props {
    sections: TimelineSection[];
    memories: AggregatedMemory[];
  }

  const { sections, memories }: Props = $props();
</script>

<div class="space-y-6">
  {#each sections as section (section.key)}
    <section>
      <h2 class="mb-2 text-xs font-medium uppercase tracking-wide text-muted-foreground">
        {section.label}
      </h2>
      <div class="space-y-2">
        {#each section.blocks as block (block.session._id)}
          <SessionBlockComponent {block} {memories} />
        {/each}
      </div>
    </section>
  {/each}
</div>
