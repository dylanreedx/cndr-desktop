<script lang="ts">
  import type { AggregatedQualityReflection } from '$lib/backend/types.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { safeParseJsonArray } from './timeline-logic.js';

  interface Props {
    reflection: AggregatedQualityReflection;
  }

  const { reflection }: Props = $props();

  // Issue count: shortcuts_taken + tests_skipped + technical_debt
  const issueCount = $derived(
    safeParseJsonArray(reflection.shortcuts_taken).length +
    safeParseJsonArray(reflection.tests_skipped).length +
    safeParseJsonArray(reflection.technical_debt).length
  );

  const typeLabel = $derived(
    reflection.reflection_type.replace(/_/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase())
  );

  const tooltipText = $derived(
    `${typeLabel} — ${issueCount} issue${issueCount !== 1 ? 's' : ''}`
  );
</script>

<Badge
  class="gap-1 bg-amber-500/10 text-[10px] text-amber-600 hover:bg-amber-500/20 dark:text-amber-400 border-amber-500/30"
  title={tooltipText}
>
  {typeLabel}
  {#if issueCount > 0}
    <span class="rounded-full bg-amber-500 px-1 text-[9px] font-medium text-white">
      {issueCount}
    </span>
  {/if}
</Badge>
