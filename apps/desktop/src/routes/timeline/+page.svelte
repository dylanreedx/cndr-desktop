<script lang="ts">
  import {
    createSessionsQuery,
    createFeaturesQuery,
    createCommitsQuery,
    createHandoffsQuery,
    createFeatureErrorsQuery,
    createQualityReflectionsQuery,
    createMemoriesQuery,
    createProjectsQuery,
  } from '$lib/query/hooks.js';
  import { Button } from '$lib/components/ui/button/index.js';
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from '$lib/components/ui/select/index.js';
  import type { TimelineFilterState, TimelineViewMode } from '$lib/board/types.js';
  import {
    buildSessionBlocks,
    buildTimelineSections,
    buildBoardColumns,
    buildTimelineFilters,
  } from './timeline-logic.js';
  import SessionListView from './SessionListView.svelte';
  import SessionBoardView from './SessionBoardView.svelte';

  // ===================
  // State
  // ===================

  let filterState = $state<TimelineFilterState>({
    selectedProject: '',
  });

  let viewMode = $state<TimelineViewMode>('timeline');

  // ===================
  // Derived filters
  // ===================

  const filters = $derived(buildTimelineFilters(filterState));

  // ===================
  // Queries — getter-property pattern for reactive filters
  // ===================

  const sessionsQuery = createSessionsQuery({
    get projectId() {
      return filters.sessionsFilters.projectId;
    },
    get limit() {
      return filters.sessionsFilters.limit;
    },
  });

  const featuresQuery = createFeaturesQuery({
    get projectId() {
      return filters.featuresFilters.projectId;
    },
    get includeArchived() {
      return filters.featuresFilters.includeArchived;
    },
    get limit() {
      return filters.featuresFilters.limit;
    },
  });

  const commitsQuery = createCommitsQuery({
    get projectId() {
      return filters.commitsFilters.projectId;
    },
    get limit() {
      return filters.commitsFilters.limit;
    },
  });

  const handoffsQuery = createHandoffsQuery({
    get projectId() {
      return filters.handoffsFilters.projectId;
    },
    get limit() {
      return filters.handoffsFilters.limit;
    },
  });

  const errorsQuery = createFeatureErrorsQuery({
    get projectId() {
      return filters.errorsFilters.projectId;
    },
    get limit() {
      return filters.errorsFilters.limit;
    },
  });

  const qualityQuery = createQualityReflectionsQuery({
    get projectId() {
      return filters.qualityFilters.projectId;
    },
    get limit() {
      return filters.qualityFilters.limit;
    },
  });

  const memoriesQuery = createMemoriesQuery({
    get projectId() {
      return filters.memoriesFilters.projectId;
    },
    get limit() {
      return filters.memoriesFilters.limit;
    },
  });

  const projectsQuery = createProjectsQuery({});

  // ===================
  // Derived data
  // ===================

  const sessionBlocks = $derived.by(() => {
    const sessions = sessionsQuery.data ?? [];
    const features = featuresQuery.data ?? [];
    const commits = commitsQuery.data ?? [];
    const handoffs = handoffsQuery.data ?? [];
    const errors = errorsQuery.data ?? [];
    const quality = qualityQuery.data ?? [];
    return buildSessionBlocks(sessions, features, commits, handoffs, errors, quality);
  });

  const timelineSections = $derived.by(() => buildTimelineSections(sessionBlocks));

  const boardColumns = $derived.by(() => {
    const features = featuresQuery.data ?? [];
    return buildBoardColumns(features);
  });

  const isLoading = $derived(
    sessionsQuery.isPending ||
    featuresQuery.isPending ||
    commitsQuery.isPending ||
    handoffsQuery.isPending ||
    errorsQuery.isPending ||
    qualityQuery.isPending
  );

  const hasError = $derived(
    sessionsQuery.isError ||
    featuresQuery.isError ||
    commitsQuery.isError ||
    handoffsQuery.isError ||
    errorsQuery.isError ||
    qualityQuery.isError
  );

  const firstError = $derived(
    sessionsQuery.error ||
    featuresQuery.error ||
    commitsQuery.error ||
    handoffsQuery.error ||
    errorsQuery.error ||
    qualityQuery.error
  );

  const memories = $derived(memoriesQuery.data ?? []);
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl">
    <h1 class="mb-6 text-2xl font-semibold tracking-tight">Timeline</h1>

    <!-- Filter & view mode bar -->
    <div class="mb-4 flex flex-wrap items-center gap-3">
      <!-- Project filter -->
      <Select
        type="single"
        value={filterState.selectedProject || undefined}
        onValueChange={(v: string) => {
          filterState.selectedProject = v ?? '';
        }}
      >
        <SelectTrigger class="w-48">
          {#if filterState.selectedProject && projectsQuery.data}
            {projectsQuery.data.find((p) => p._id === filterState.selectedProject)?._displayName ?? 'Unknown project'}
          {:else}
            All projects
          {/if}
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="">All projects</SelectItem>
          {#if projectsQuery.data}
            {#each projectsQuery.data as project (project._id)}
              <SelectItem value={project._id}>{project._displayName}</SelectItem>
            {/each}
          {/if}
        </SelectContent>
      </Select>

      <!-- Spacer -->
      <span class="flex-1"></span>

      <!-- View mode toggle -->
      <div class="flex items-center rounded-md border border-border bg-muted p-0.5">
        <Button
          variant={viewMode === 'timeline' ? 'default' : 'ghost'}
          size="sm"
          class="h-7 px-3 text-xs"
          onclick={() => { viewMode = 'timeline'; }}
        >
          Timeline
        </Button>
        <Button
          variant={viewMode === 'board' ? 'default' : 'ghost'}
          size="sm"
          class="h-7 px-3 text-xs"
          onclick={() => { viewMode = 'board'; }}
        >
          Board
        </Button>
      </div>
    </div>

    {#if isLoading}
      <!-- Loading skeleton -->
      <div class="space-y-2">
        {#each { length: 5 } as _}
          <div class="h-14 w-full animate-pulse rounded-lg bg-muted"></div>
        {/each}
      </div>

    {:else if hasError}
      <!-- Error state -->
      <p class="text-destructive">Error loading timeline: {firstError}</p>

    {:else if viewMode === 'timeline' && timelineSections.length === 0}
      <!-- Empty state (timeline) -->
      <div class="flex min-h-48 items-center justify-center text-muted-foreground">
        No sessions found
      </div>

    {:else if viewMode === 'board'}
      <SessionBoardView columns={boardColumns} />

    {:else}
      <SessionListView sections={timelineSections} {memories} />
    {/if}
  </div>
</div>
