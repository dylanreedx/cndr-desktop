<script lang="ts">
  import { Handle, Position } from '@xyflow/svelte';
  import type { NodeProps } from '@xyflow/svelte';
  import { importanceBorderColor, MEMORY_TYPE_LABELS } from './graph-logic.js';

  // NodeProps provides: id, data, selected, dragging, etc.
  let { data }: NodeProps = $props();

  const borderColor = $derived(importanceBorderColor((data.importance as number) ?? 0));
  const label = $derived((data.label as string) ?? '');
  const truncatedLabel = $derived(label.length > 32 ? label.slice(0, 32) + '...' : label);
  const typeLabel = $derived(MEMORY_TYPE_LABELS[data.memoryType as string] ?? data.memoryType);
  const importancePercent = $derived(Math.round(((data.importance as number) ?? 0) * 100));
</script>

<div
  class="relative flex min-w-[160px] max-w-[200px] flex-col gap-1 rounded-lg border-2 bg-card px-3 py-2 shadow-sm cursor-pointer transition-shadow hover:shadow-md"
  style="border-color: {borderColor};"
  onclick={() => {
    if (data.onNodeClick) {
      (data.onNodeClick as (memory: unknown) => void)(data.memory);
    }
  }}
  role="button"
  tabindex="0"
  onkeydown={(e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      if (data.onNodeClick) {
        (data.onNodeClick as (memory: unknown) => void)(data.memory);
      }
    }
  }}
>
  <!-- Target handle (top) -->
  <Handle type="target" position={Position.Top} />

  <!-- Label -->
  <p class="text-xs font-semibold leading-tight text-card-foreground" title={label}>
    {truncatedLabel}
  </p>

  <!-- Bottom row: type badge + importance -->
  <div class="flex items-center justify-between gap-1">
    <span class="rounded bg-muted px-1 py-0.5 text-[10px] leading-none text-muted-foreground">
      {typeLabel}
    </span>
    <span class="text-[10px] leading-none tabular-nums text-muted-foreground">
      {importancePercent}%
    </span>
  </div>

  <!-- Source handle (bottom) -->
  <Handle type="source" position={Position.Bottom} />
</div>
