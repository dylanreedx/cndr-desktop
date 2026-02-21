<script lang="ts">
  import type { AggregatedHandoff } from '$lib/backend/types.js';
  import { safeParseJsonArray } from './timeline-logic.js';

  interface Props {
    handoff: AggregatedHandoff;
  }

  const { handoff }: Props = $props();

  const truncatedTask = $derived(
    handoff.current_task
      ? handoff.current_task.length > 40
        ? handoff.current_task.slice(0, 40) + '…'
        : handoff.current_task
      : 'Handoff'
  );

  const nextStepsCount = $derived(safeParseJsonArray(handoff.next_steps).length);
</script>

<span
  class="inline-flex items-center gap-1 rounded-full bg-blue-500/10 px-2 py-0.5 text-[11px] text-blue-600 dark:text-blue-400"
  title={handoff.current_task ?? 'Session handoff'}
>
  <svg
    xmlns="http://www.w3.org/2000/svg"
    viewBox="0 0 16 16"
    fill="currentColor"
    class="size-3 shrink-0"
  >
    <path
      fill-rule="evenodd"
      d="M2 8a.75.75 0 0 1 .75-.75h8.69L8.22 4.03a.75.75 0 0 1 1.06-1.06l4.5 4.5a.75.75 0 0 1 0 1.06l-4.5 4.5a.75.75 0 0 1-1.06-1.06l3.22-3.22H2.75A.75.75 0 0 1 2 8Z"
      clip-rule="evenodd"
    />
  </svg>
  <span class="max-w-[160px] truncate">{truncatedTask}</span>
  {#if nextStepsCount > 0}
    <span class="rounded-full bg-blue-500 px-1 text-[9px] font-medium text-white">
      {nextStepsCount}
    </span>
  {/if}
</span>
