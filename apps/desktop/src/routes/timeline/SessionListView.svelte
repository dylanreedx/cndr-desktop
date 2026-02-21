<script lang="ts">
  import type { SessionBlock } from '$lib/board/types.js';
  import type { AggregatedMemory } from '$lib/backend/types.js';
  import SessionBlockComponent from './SessionBlock.svelte';

  interface Props {
    blocks: SessionBlock[];
    memories: AggregatedMemory[];
  }

  const { blocks, memories }: Props = $props();
</script>

<div class="space-y-2">
  {#each blocks as block (block.session._id)}
    <SessionBlockComponent {block} {memories} />
  {/each}
</div>
