<script lang="ts">
  import type { AggregatedFeatureError } from '$lib/backend/types.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { errorTypeLabel } from './timeline-logic.js';

  interface Props {
    error: AggregatedFeatureError;
  }

  const { error }: Props = $props();

  const label = $derived(errorTypeLabel(error.error_type));
  const tooltipText = $derived(
    `${label} (attempt ${error.attempt_number})\n${error.error}`
  );
</script>

<Badge variant="destructive" class="gap-1 text-[10px]" title={tooltipText}>
  {label}
  {#if error.attempt_number > 1}
    <span class="opacity-70">#{error.attempt_number}</span>
  {/if}
</Badge>
