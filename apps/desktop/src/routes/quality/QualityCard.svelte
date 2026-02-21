<script lang="ts">
  import { formatDistanceToNow } from 'date-fns';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { Card, CardContent } from '$lib/components/ui/card/index.js';
  import type { AggregatedQualityReflection } from '$lib/backend/types.js';
  import {
    ISSUE_FIELDS,
    parseJsonArray,
    reflectionTypeLabel,
    reflectionTypeBadgeVariant,
    countIssues,
  } from './quality-logic.js';

  // ===================
  // Props
  // ===================

  let { reflection }: { reflection: AggregatedQualityReflection } = $props();

  // ===================
  // Derived display values
  // ===================

  const typeVariant = $derived(reflectionTypeBadgeVariant(reflection.reflection_type));
  const typeLabel = $derived(reflectionTypeLabel(reflection.reflection_type));
  const issueCount = $derived(countIssues(reflection));
  const isResolved = $derived(reflection.resolved === 1);

  const relativeTime = $derived((): string => {
    const ts = reflection.created_at;
    if (!ts) return '';
    return formatDistanceToNow(new Date(ts * 1000), { addSuffix: true });
  });

  // Expand/collapse state
  let expanded = $state(false);

  // Issue sections: only fields with at least one item
  const issueSections = $derived(
    ISSUE_FIELDS.map((field) => ({
      label: field.label,
      items: parseJsonArray(reflection[field.key]),
    })).filter((section) => section.items.length > 0),
  );
</script>

<Card class="flex flex-col transition-colors">
  <CardContent class="flex flex-1 flex-col p-4">
    <!-- Header row: type badge, resolved badge, issue count -->
    <div class="mb-2 flex items-start gap-2">
      <Badge variant={typeVariant} class="shrink-0 text-xs">
        {typeLabel}
      </Badge>

      {#if isResolved}
        <Badge variant="secondary" class="shrink-0 text-xs">Resolved</Badge>
      {:else if issueCount > 0}
        <Badge variant="destructive" class="shrink-0 text-xs">
          {issueCount} issue{issueCount !== 1 ? 's' : ''}
        </Badge>
      {:else}
        <Badge variant="outline" class="shrink-0 text-xs text-muted-foreground">No issues</Badge>
      {/if}

      <div class="flex-1"></div>

      <!-- Source alias -->
      <span class="shrink-0 text-xs text-muted-foreground">{reflection._sourceAlias}</span>
    </div>

    <!-- Relative time -->
    {#if relativeTime()}
      <p class="mb-2 text-xs text-muted-foreground">{relativeTime()}</p>
    {/if}

    <!-- Expand toggle (only when there are issues) -->
    {#if issueSections.length > 0}
      <button
        type="button"
        onclick={() => (expanded = !expanded)}
        class="mb-2 self-start text-xs text-muted-foreground underline-offset-2 hover:text-foreground hover:underline"
      >
        {expanded ? 'Hide details' : 'Show details'}
      </button>
    {/if}

    <!-- Expandable issue sections -->
    {#if expanded && issueSections.length > 0}
      <div class="mb-2 space-y-3">
        {#each issueSections as section (section.label)}
          <div>
            <p class="mb-1 text-xs font-medium text-foreground">{section.label}</p>
            <ul class="space-y-0.5 pl-3">
              {#each section.items as item (item)}
                <li class="list-disc text-xs text-muted-foreground">{item}</li>
              {/each}
            </ul>
          </div>
        {/each}
      </div>
    {/if}

    <!-- Resolution notes footer -->
    {#if isResolved && reflection.resolved_notes}
      <div class="mt-auto border-t pt-2">
        <p class="text-xs font-medium text-muted-foreground">Resolution notes</p>
        <p class="text-xs text-muted-foreground">{reflection.resolved_notes}</p>
      </div>
    {/if}
  </CardContent>
</Card>
