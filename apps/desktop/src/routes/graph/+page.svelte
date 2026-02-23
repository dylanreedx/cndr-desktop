<script lang="ts">
  import '@xyflow/svelte/dist/style.css';
  import { SvelteFlow, Background, Controls } from '@xyflow/svelte';
  import { createMemoriesQuery, createMemoryAssociationsQuery } from '$lib/query/hooks.js';
  import { buildGraphData } from '$lib/knowledge/graph-data.js';
  import type { GraphFilterState } from './graph-logic.js';
  import {
    buildGraphQueryFilters,
    adaptMemories,
    adaptAssociations,
    GRAPH_DEBOUNCE_MS,
    RELATION_COLORS,
  } from './graph-logic.js';
  import { applyForceLayout } from './graph-layout.js';
  import MemoryNode from './MemoryNode.svelte';
  import GraphFilters from './GraphFilters.svelte';
  import GraphLegend from './GraphLegend.svelte';
  import MemoryDetail from './MemoryDetail.svelte';

  // ===================
  // nodeTypes — must be stable (module scope)
  // ===================
  const nodeTypes = { memory: MemoryNode };

  // ===================
  // State
  // ===================

  let filterState = $state<GraphFilterState>({
    memoryType: '',
    minImportance: 0,
    searchQuery: '',
  });

  let selectedMemoryId = $state<string | null>(null);
  let debouncedSearch = $state('');

  // ===================
  // Debounce search
  // ===================

  $effect(() => {
    const value = filterState.searchQuery;
    const timer = setTimeout(() => {
      debouncedSearch = value;
    }, GRAPH_DEBOUNCE_MS);
    return () => clearTimeout(timer);
  });

  // ===================
  // Queries with getter-property pattern for reactivity
  // ===================

  const queryFilters = $derived(buildGraphQueryFilters(filterState));

  const memoriesQuery = createMemoriesQuery({
    get memoryType() {
      return queryFilters.memoryFilters.memoryType;
    },
    get minImportance() {
      return queryFilters.memoryFilters.minImportance;
    },
    get limit() {
      return queryFilters.memoryFilters.limit;
    },
  });

  const associationsQuery = createMemoryAssociationsQuery({
    get limit() {
      return queryFilters.associationFilters.limit;
    },
  });

  // ===================
  // Adapt aggregated → plain types
  // ===================

  const rawMemories = $derived(memoriesQuery.data ?? []);
  const rawAssociations = $derived(associationsQuery.data ?? []);

  // Apply client-side search filter on top of server filters
  const filteredAgg = $derived(
    debouncedSearch.length >= 2
      ? rawMemories.filter(
          (m) =>
            m.name.toLowerCase().includes(debouncedSearch.toLowerCase()) ||
            m.content.toLowerCase().includes(debouncedSearch.toLowerCase())
        )
      : rawMemories
  );

  const memories = $derived(adaptMemories(filteredAgg));
  const associations = $derived(adaptAssociations(rawAssociations));

  // ===================
  // Build graph data → apply layout → xyflow nodes/edges
  // ===================

  const graphData = $derived(buildGraphData(memories, associations));

  // typed 'memory' for custom node
  const graphDataWithType = $derived({
    nodes: graphData.nodes.map((n) => ({
      ...n,
      type: 'memory',
      data: {
        ...n.data,
        onNodeClick: (memory: unknown) => {
          const m = memory as { id: string };
          selectedMemoryId = selectedMemoryId === m.id ? null : m.id;
        },
      },
    })),
    edges: graphData.edges.map((e) => ({
      ...e,
      style: `stroke: ${RELATION_COLORS[(e.data?.relationshipType as string) ?? ''] ?? '#6b7280'}; stroke-width: 2;`,
    })),
  });

  const layoutNodes = $derived(applyForceLayout(graphDataWithType.nodes as any, graphDataWithType.edges as any));

  // Use $state.raw to avoid deep proxying large arrays for xyflow
  let flowNodes = $state.raw<typeof layoutNodes>([]);
  let flowEdges = $state.raw<typeof graphDataWithType.edges>([]);

  $effect(() => {
    flowNodes = layoutNodes;
    flowEdges = graphDataWithType.edges;
  });

  // ===================
  // Active relation types in current edge set
  // ===================

  const activeRelations = $derived(
    [...new Set(graphDataWithType.edges.map((e) => (e.data?.relationshipType as string) ?? ''))]
      .filter(Boolean)
  );

  // ===================
  // Handlers
  // ===================

  function handleFilterChange(newState: GraphFilterState) {
    filterState = newState;
  }

  function handleCloseDetail() {
    selectedMemoryId = null;
  }

  const isLoading = $derived(memoriesQuery.isPending || associationsQuery.isPending);
  const isError = $derived(memoriesQuery.isError || associationsQuery.isError);
</script>

<div class="flex h-full overflow-hidden">
  <!-- Left filter sidebar -->
  <aside class="w-64 shrink-0 border-r bg-card">
    <GraphFilters
      {filterState}
      nodeCount={flowNodes.length}
      onchange={handleFilterChange}
    />
  </aside>

  <!-- Main canvas -->
  <div class="relative flex-1 overflow-hidden">
    {#if isError}
      <div class="flex h-full items-center justify-center">
        <p class="text-sm text-destructive">Failed to load graph data.</p>
      </div>
    {:else if isLoading}
      <div class="flex h-full items-center justify-center">
        <div class="flex flex-col items-center gap-2 text-muted-foreground">
          <svg
            xmlns="http://www.w3.org/2000/svg"
            fill="none"
            viewBox="0 0 24 24"
            stroke-width="1.75"
            stroke="currentColor"
            class="size-8 animate-spin"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"
            />
          </svg>
          <span class="text-xs">Loading graph...</span>
        </div>
      </div>
    {:else if flowNodes.length === 0}
      <div class="flex h-full items-center justify-center">
        <div class="flex flex-col items-center gap-2 text-muted-foreground">
          <svg
            xmlns="http://www.w3.org/2000/svg"
            fill="none"
            viewBox="0 0 24 24"
            stroke-width="1.75"
            stroke="currentColor"
            class="size-10"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M7.5 8.25h9m-9 3H12m-9.75 1.51c0 1.6 1.123 2.994 2.707 3.227 1.129.166 2.27.293 3.423.379.35.026.67.21.865.501L12 21l2.755-4.133a1.14 1.14 0 0 1 .865-.501 48.172 48.172 0 0 0 3.423-.379c1.584-.233 2.707-1.626 2.707-3.228V6.741c0-1.602-1.123-2.995-2.707-3.228A48.394 48.394 0 0 0 12 3c-2.392 0-4.744.175-7.043.513C3.373 3.746 2.25 5.14 2.25 6.741v6.018Z"
            />
          </svg>
          <p class="text-sm">No memories to display</p>
          <p class="text-xs">Try adjusting your filters</p>
        </div>
      </div>
    {:else}
      <SvelteFlow
        nodes={flowNodes}
        edges={flowEdges}
        {nodeTypes}
        fitView
        panOnScroll
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable={true}
        colorMode="system"
      >
        <Background />
        <Controls />
        <GraphLegend {activeRelations} />
      </SvelteFlow>
    {/if}
  </div>

  <!-- Right detail panel -->
  {#if selectedMemoryId}
    <MemoryDetail
      memoryId={selectedMemoryId}
      memories={rawMemories}
      onclose={handleCloseDetail}
    />
  {/if}
</div>
