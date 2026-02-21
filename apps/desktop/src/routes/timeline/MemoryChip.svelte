<script lang="ts">
  import type { AggregatedMemory } from '$lib/backend/types.js';
  import { Badge } from '$lib/components/ui/badge/index.js';

  interface Props {
    memory: AggregatedMemory;
  }

  const { memory }: Props = $props();

  const truncatedName = $derived(
    memory.name.length > 30 ? memory.name.slice(0, 30) + '…' : memory.name
  );
</script>

<Badge variant="outline" class="text-[10px] font-normal" title={memory.name}>
  {truncatedName}
</Badge>
