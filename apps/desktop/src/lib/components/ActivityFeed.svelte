<script lang="ts">
  import { createActivityFeedQuery } from '$lib/query/hooks.js';
  import { Button } from '$lib/components/ui/button/index.js';
  import FeedCard from './FeedCard.svelte';
  import type { ActivityItem } from '$lib/backend/types.js';

  let {
    sourceAlias = null,
    projectId = null,
    entityKinds = null,
  }: {
    sourceAlias?: string | null;
    projectId?: string | null;
    entityKinds?: string[] | null;
  } = $props();

  // Cursor-based pagination state
  let cursor = $state<string | null>(null);
  let allItems = $state<ActivityItem[]>([]);

  const feedQuery = createActivityFeedQuery({
    get sourceAlias() { return sourceAlias ?? undefined; },
    get projectId() { return projectId ?? undefined; },
    get entityKinds() { return entityKinds ?? undefined; },
    limit: 20,
    get cursor() { return cursor ?? undefined; },
  });

  // Append or replace items when query data changes
  $effect(() => {
    const data = feedQuery.data;
    if (!data) return;

    if (cursor === null) {
      // First page — replace all items
      allItems = data.items;
    } else {
      // Append page, dedup by _id
      const existingIds = new Set(allItems.map((i) => i._id));
      const newItems = data.items.filter((i) => !existingIds.has(i._id));
      allItems = [...allItems, ...newItems];
    }
  });

  // Reset when filter props change (sourceAlias, projectId, entityKinds)
  $effect(() => {
    // Access props to create reactive dependency
    void sourceAlias;
    void projectId;
    void entityKinds;

    cursor = null;
    allItems = [];
  });

  function loadMore() {
    const data = feedQuery.data;
    if (data?.nextCursor) {
      cursor = data.nextCursor;
    }
  }

  const hasMore = $derived(feedQuery.data?.hasMore ?? false);
</script>

<div class="flex h-full min-h-0 flex-col">
  <div class="shrink-0 border-b px-4 py-3">
    <h2 class="text-sm font-semibold">Activity</h2>
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto">
    {#if feedQuery.isPending && allItems.length === 0}
      <!-- Loading skeleton -->
      <div class="flex flex-col">
        {#each Array(5) as _}
          <div class="flex items-start gap-3 border-b px-4 py-3">
            <div class="mt-1.5 h-2 w-2 shrink-0 animate-pulse rounded-full bg-muted"></div>
            <div class="flex-1 space-y-1.5">
              <div class="h-3 w-24 animate-pulse rounded bg-muted"></div>
              <div class="h-4 w-full animate-pulse rounded bg-muted"></div>
              <div class="h-3 w-32 animate-pulse rounded bg-muted"></div>
            </div>
          </div>
        {/each}
      </div>
    {:else if feedQuery.isError}
      <div class="px-4 py-6 text-center">
        <p class="text-sm text-destructive">Failed to load activity</p>
        <p class="mt-1 text-xs text-muted-foreground">{feedQuery.error}</p>
      </div>
    {:else if allItems.length === 0}
      <div class="px-4 py-6 text-center">
        <p class="text-sm text-muted-foreground">No activity yet</p>
      </div>
    {:else}
      <div class="flex flex-col">
        {#each allItems as item (item._id)}
          <FeedCard {item} />
        {/each}
      </div>
    {/if}
  </div>

  {#if hasMore && allItems.length > 0}
    <div class="shrink-0 border-t px-4 py-3">
      <Button
        variant="outline"
        size="sm"
        class="w-full"
        onclick={loadMore}
        disabled={feedQuery.isFetching}
      >
        {feedQuery.isFetching ? 'Loading...' : 'Load more'}
      </Button>
    </div>
  {/if}
</div>
