<script lang="ts">
  import type { AggregatedCommit } from '$lib/backend/types.js';
  import { safeParseJsonArray } from './timeline-logic.js';

  interface Props {
    commit: AggregatedCommit;
  }

  const { commit }: Props = $props();

  const shortHash = $derived(commit.commit_hash.slice(0, 7));
  const files = $derived(safeParseJsonArray(commit.files_changed));
  const fileCount = $derived(files.length);
  const tooltipText = $derived(
    [commit.message, fileCount > 0 ? `${fileCount} file${fileCount !== 1 ? 's' : ''} changed` : '']
      .filter(Boolean)
      .join('\n')
  );
</script>

<span
  class="inline-flex items-center gap-1 rounded-full bg-green-500/10 px-1.5 py-0.5 text-[10px] font-mono text-green-600 dark:text-green-400"
  title={tooltipText}
>
  <span class="h-1.5 w-1.5 rounded-full bg-green-500 shrink-0"></span>
  {shortHash}
  {#if fileCount > 0}
    <span class="text-green-500/70">{fileCount}f</span>
  {/if}
</span>
