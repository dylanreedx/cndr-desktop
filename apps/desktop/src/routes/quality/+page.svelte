<script lang="ts">
  import { createQualityReflectionsQuery, createProjectsQuery } from '$lib/query/hooks.js';
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from '$lib/components/ui/select/index.js';
  import QualityCard from './QualityCard.svelte';
  import {
    ALL_REFLECTION_TYPES,
    REFLECTION_TYPE_LABELS,
    buildQualityFilters,
    reflectionTypeLabel,
  } from './quality-logic.js';

  // ===================
  // State
  // ===================

  let reflectionTypeFilter = $state('');
  let includeResolved = $state(false);
  let selectedProject = $state('');

  // ===================
  // Projects query (for dropdown)
  // ===================

  const projectsQuery = createProjectsQuery({});

  // ===================
  // Quality reflections query (getter-property pattern for reactivity)
  // ===================

  const qualityFilters = $derived(
    buildQualityFilters({
      reflectionType: reflectionTypeFilter,
      includeResolved,
      selectedProject,
    }),
  );

  const qualityQuery = createQualityReflectionsQuery({
    get reflectionType() {
      return qualityFilters.reflectionType;
    },
    get includeResolved() {
      return qualityFilters.includeResolved;
    },
    get projectId() {
      return qualityFilters.projectId;
    },
    get limit() {
      return qualityFilters.limit;
    },
  });

  // ===================
  // Active query data
  // ===================

  const isLoading = $derived(qualityQuery.isPending);
  const isError = $derived(qualityQuery.isError);
  const errorMessage = $derived(qualityQuery.error);
  const reflections = $derived(qualityQuery.data ?? []);
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl">
    <h1 class="mb-6 text-2xl font-semibold tracking-tight">Quality Reflections</h1>

    <!-- Filter bar -->
    <div class="mb-4 flex flex-wrap items-center gap-3">
      <!-- Reflection type filter -->
      <Select
        type="single"
        value={reflectionTypeFilter || undefined}
        onValueChange={(v: string) => {
          reflectionTypeFilter = v ?? '';
        }}
      >
        <SelectTrigger class="w-48">
          {reflectionTypeFilter ? reflectionTypeLabel(reflectionTypeFilter) : 'All types'}
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="">All types</SelectItem>
          {#each ALL_REFLECTION_TYPES as type (type)}
            <SelectItem value={type}>{REFLECTION_TYPE_LABELS[type]}</SelectItem>
          {/each}
        </SelectContent>
      </Select>

      <!-- Project filter -->
      <Select
        type="single"
        value={selectedProject || undefined}
        onValueChange={(v: string) => {
          selectedProject = v ?? '';
        }}
      >
        <SelectTrigger class="w-48">
          {#if selectedProject && projectsQuery.data}
            {projectsQuery.data.find((p) => p.id === selectedProject)?.name ?? 'Unknown'}
          {:else}
            All projects
          {/if}
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="">All projects</SelectItem>
          {#if projectsQuery.data}
            {#each projectsQuery.data as project (project._id)}
              <SelectItem value={project.id}>{project.name}</SelectItem>
            {/each}
          {/if}
        </SelectContent>
      </Select>

      <!-- Include resolved checkbox -->
      <label class="flex cursor-pointer items-center gap-2 text-sm">
        <input
          type="checkbox"
          bind:checked={includeResolved}
          class="h-4 w-4 rounded border-input accent-primary"
        />
        Include resolved
      </label>
    </div>

    {#if isLoading}
      <!-- Skeleton state: 6 cards -->
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {#each { length: 6 } as _}
          <div class="animate-pulse rounded-lg border bg-card p-4">
            <div class="mb-2 flex items-start gap-2">
              <div class="h-5 w-24 rounded bg-muted"></div>
              <div class="h-5 w-16 rounded bg-muted"></div>
            </div>
            <div class="mb-2 space-y-1.5">
              <div class="h-3 w-full rounded bg-muted"></div>
              <div class="h-3 w-5/6 rounded bg-muted"></div>
            </div>
            <div class="h-3 w-1/3 rounded bg-muted"></div>
          </div>
        {/each}
      </div>

    {:else if isError}
      <!-- Error state -->
      <p class="text-destructive">Error loading quality reflections: {errorMessage}</p>

    {:else if reflections.length === 0}
      <!-- Empty state (context-aware) -->
      <div class="flex min-h-48 items-center justify-center text-muted-foreground">
        {#if reflectionTypeFilter && selectedProject && projectsQuery.data}
          No {reflectionTypeLabel(reflectionTypeFilter)} reflections for "{projectsQuery.data.find(
            (p) => p.id === selectedProject,
          )?.name ?? selectedProject}"
        {:else if reflectionTypeFilter}
          No {reflectionTypeLabel(reflectionTypeFilter)} reflections
        {:else if selectedProject && projectsQuery.data}
          No reflections for "{projectsQuery.data.find((p) => p.id === selectedProject)?.name ??
            selectedProject}"
        {:else if !includeResolved}
          No unresolved quality issues — all clear
        {:else}
          No quality reflections recorded yet
        {/if}
      </div>

    {:else}
      <!-- Card grid -->
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {#each reflections as reflection (reflection._id)}
          <QualityCard {reflection} />
        {/each}
      </div>

      <!-- Result count footer -->
      <p class="mt-4 text-center text-xs text-muted-foreground">
        {reflections.length} reflection{reflections.length !== 1 ? 's' : ''}
        {#if reflectionTypeFilter}
          of type "{reflectionTypeLabel(reflectionTypeFilter)}"
        {/if}
        {#if selectedProject && projectsQuery.data}
          in "{projectsQuery.data.find((p) => p.id === selectedProject)?.name ?? selectedProject}"
        {/if}
      </p>
    {/if}
  </div>
</div>
