<script lang="ts">
  import type { SessionBlock } from '$lib/board/types.js';
  import type { AggregatedMemory, ActivityItem } from '$lib/backend/types.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { Button } from '$lib/components/ui/button/index.js';
  import { formatDistanceToNow } from 'date-fns';
  import {
    formatDuration,
    sessionStatusLabel,
    sessionStatusColorClass,
  } from './timeline-logic.js';
  import FeatureCard from './FeatureCard.svelte';
  import ActivityItemRenderer from './ActivityItemRenderer.svelte';
  import MemoryChip from './MemoryChip.svelte';

  interface Props {
    block: SessionBlock;
    memories: AggregatedMemory[];
    expanded?: boolean;
  }

  let { block, memories, expanded = $bindable(false) }: Props = $props();

  const session = $derived(block.session);

  const relativeTime = $derived(
    session.started_at
      ? formatDistanceToNow(new Date(session.started_at * 1000), { addSuffix: true })
      : null
  );

  const duration = $derived(formatDuration(block.durationMs));

  const statusLabel = $derived(sessionStatusLabel(session.status));
  const statusColor = $derived(sessionStatusColorClass(session.status));

  // Build activity items from commits, handoffs, errors, quality reflections
  const activityItems = $derived<ActivityItem[]>([
    ...block.commits.map((c) => ({ ...c, _kind: 'commit' as const })),
    ...block.handoffs.map((h) => ({ ...h, _kind: 'handoff' as const })),
    ...block.errors.map((e) => ({ ...e, _kind: 'feature_error' as const })),
    ...block.qualityReflections.map((r) => ({ ...r, _kind: 'quality_reflection' as const })),
  ]);

  // Filter memories that belong to this session's project
  const sessionMemories = $derived(
    memories.filter((m) => m._projectId === session._projectId)
  );

  function toggleExpanded() {
    expanded = !expanded;
  }
</script>

<div class="rounded-lg border border-border bg-card">
  <!-- Header row -->
  <button
    type="button"
    class="flex w-full items-center gap-2 px-4 py-3 text-left hover:bg-accent/50 transition-colors rounded-lg"
    onclick={toggleExpanded}
    aria-expanded={expanded}
  >
    <!-- Session number + source -->
    <span class="font-mono text-sm font-medium text-card-foreground">
      #{session.session_number}
    </span>

    <!-- Status badge -->
    <Badge
      variant="outline"
      class="text-[10px] {statusColor} border-current/30"
    >
      {statusLabel}
    </Badge>

    <!-- Source alias -->
    {#if session._sourceAlias}
      <span class="text-xs text-muted-foreground truncate max-w-[120px]">
        {session._sourceAlias}
      </span>
    {/if}

    <!-- Duration -->
    {#if duration}
      <span class="text-xs text-muted-foreground">{duration}</span>
    {/if}

    <!-- Spacer -->
    <span class="flex-1"></span>

    <!-- Relative time -->
    {#if relativeTime}
      <span class="text-xs text-muted-foreground">{relativeTime}</span>
    {/if}

    <!-- Expand/collapse chevron -->
    <svg
      xmlns="http://www.w3.org/2000/svg"
      fill="none"
      viewBox="0 0 24 24"
      stroke-width="2"
      stroke="currentColor"
      class="size-3.5 text-muted-foreground shrink-0 transition-transform {expanded ? 'rotate-180' : ''}"
    >
      <path stroke-linecap="round" stroke-linejoin="round" d="m19.5 8.25-7.5 7.5-7.5-7.5" />
    </svg>
  </button>

  {#if !expanded}
    <!-- Collapsed summary chips -->
    <div class="flex flex-wrap items-center gap-1.5 px-4 pb-3">
      {#if block.errorCount > 0}
        <span class="inline-flex items-center gap-1 rounded-full bg-destructive/10 px-2 py-0.5 text-[10px] text-destructive">
          {block.errorCount} error{block.errorCount !== 1 ? 's' : ''}
        </span>
      {/if}
      {#if block.commitCount > 0}
        <span class="inline-flex items-center gap-1 rounded-full bg-green-500/10 px-2 py-0.5 text-[10px] text-green-600 dark:text-green-400">
          {block.commitCount} commit{block.commitCount !== 1 ? 's' : ''}
        </span>
      {/if}
      {#if block.hasHandoff}
        <span class="inline-flex items-center gap-1 rounded-full bg-blue-500/10 px-2 py-0.5 text-[10px] text-blue-600 dark:text-blue-400">
          handoff
        </span>
      {/if}
      {#if block.features.length > 0}
        <span class="text-[10px] text-muted-foreground">
          {block.features.length} feature{block.features.length !== 1 ? 's' : ''}
        </span>
      {/if}
    </div>
  {:else}
    <!-- Expanded content -->
    <div class="px-4 pb-4 space-y-3 border-t border-border/50 pt-3">
      <!-- Features row -->
      {#if block.features.length > 0}
        <div>
          <p class="mb-1.5 text-[10px] font-medium uppercase tracking-wide text-muted-foreground">
            Features
          </p>
          <div class="flex flex-wrap gap-1.5">
            {#each block.features as feature (feature._id)}
              <FeatureCard {feature} compact={true} />
            {/each}
          </div>
        </div>
      {/if}

      <!-- Activity items row -->
      {#if activityItems.length > 0}
        <div>
          <p class="mb-1.5 text-[10px] font-medium uppercase tracking-wide text-muted-foreground">
            Activity
          </p>
          <div class="flex flex-wrap gap-1.5">
            {#each activityItems as item (item._id)}
              <ActivityItemRenderer {item} />
            {/each}
          </div>
        </div>
      {/if}

      <!-- Memory strip -->
      {#if sessionMemories.length > 0}
        <div>
          <p class="mb-1.5 text-[10px] font-medium uppercase tracking-wide text-muted-foreground">
            Memories
          </p>
          <div class="flex flex-wrap gap-1.5">
            {#each sessionMemories.slice(0, 8) as memory (memory._id)}
              <MemoryChip {memory} />
            {/each}
            {#if sessionMemories.length > 8}
              <span class="text-[10px] text-muted-foreground">+{sessionMemories.length - 8} more</span>
            {/if}
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>
