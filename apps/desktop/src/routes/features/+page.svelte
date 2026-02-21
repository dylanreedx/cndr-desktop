<script lang="ts">
  import { createFeaturesQuery, createProjectsQuery } from '$lib/query/hooks.js';
  import {
    Card,
    CardContent,
  } from '$lib/components/ui/card/index.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from '$lib/components/ui/table/index.js';
  import { Button } from '$lib/components/ui/button/index.js';
  import { Input } from '$lib/components/ui/input/index.js';
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from '$lib/components/ui/select/index.js';
  import { featureStatusVariant } from '../projects/projects-logic.js';
  import {
    PAGE_SIZE,
    ALL_FEATURE_STATUSES,
    STATUS_LABELS,
    buildFeaturesFilters,
    hasPrevPage,
    hasNextPage,
    type FilterState,
  } from './features-logic.js';

  // ===================
  // State
  // ===================

  let filterState = $state<FilterState>({
    status: '',
    selectedProject: '',
    search: '',
    includeArchived: false,
  });

  let currentPage = $state(0);

  // Raw text input — debounced before it reaches filterState.search
  let searchInput = $state('');

  // ===================
  // Debounce search input → filterState.search
  // ===================

  $effect(() => {
    const value = searchInput;
    const timer = setTimeout(() => {
      filterState.search = value;
    }, 300);
    return () => clearTimeout(timer);
  });

  // ===================
  // Reset page when non-search filters change
  // ===================

  $effect(() => {
    // Read reactive deps to track
    void filterState.status;
    void filterState.selectedProject;
    currentPage = 0;
  });

  // ===================
  // Derived filters object (reactive proxy via getters)
  // ===================

  const featuresFilters = $derived(buildFeaturesFilters(filterState, currentPage));

  // ===================
  // Queries
  // ===================

  // Features query — uses getter-property pattern so TanStack re-runs when
  // featuresFilters changes (reactive proxy).
  const featuresQuery = createFeaturesQuery({
    get status() {
      return featuresFilters.status;
    },
    get projectId() {
      return featuresFilters.projectId;
    },
    get search() {
      return featuresFilters.search;
    },
    get includeArchived() {
      return featuresFilters.includeArchived;
    },
    get limit() {
      return featuresFilters.limit;
    },
    get offset() {
      return featuresFilters.offset;
    },
  });

  // Projects query for the project dropdown
  const projectsQuery = createProjectsQuery({});

  // ===================
  // Derived display data
  // ===================

  // Slice off the +1 sentinel row before rendering
  const displayedFeatures = $derived((featuresQuery.data ?? []).slice(0, PAGE_SIZE));

  const isLoading = $derived(featuresQuery.isPending);
  const isError = $derived(featuresQuery.isError);
  const errorMessage = $derived(featuresQuery.error);

  const prevPageAvailable = $derived(hasPrevPage(currentPage));
  const nextPageAvailable = $derived(
    hasNextPage(featuresQuery.data?.length ?? 0, PAGE_SIZE)
  );
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl">
    <h1 class="mb-6 text-2xl font-semibold tracking-tight">Features</h1>

    <!-- Filter bar -->
    <div class="mb-4 flex flex-wrap items-center gap-3">
      <!-- Status filter -->
      <Select
        type="single"
        value={filterState.status || undefined}
        onValueChange={(v: string) => {
          filterState.status = v ?? '';
        }}
      >
        <SelectTrigger class="w-40">
          {filterState.status ? STATUS_LABELS[filterState.status as keyof typeof STATUS_LABELS] : 'All statuses'}
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="">All statuses</SelectItem>
          {#each ALL_FEATURE_STATUSES as status (status)}
            <SelectItem value={status}>{STATUS_LABELS[status]}</SelectItem>
          {/each}
        </SelectContent>
      </Select>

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

      <!-- Search input -->
      <Input
        type="search"
        placeholder="Search features..."
        class="w-56"
        bind:value={searchInput}
      />

      <!-- Include archived checkbox -->
      <label class="flex cursor-pointer items-center gap-2 text-sm text-muted-foreground">
        <input
          type="checkbox"
          class="rounded border-input"
          checked={filterState.includeArchived}
          onchange={(e) => {
            filterState.includeArchived = (e.currentTarget as HTMLInputElement).checked;
            currentPage = 0;
          }}
        />
        Include archived
      </label>
    </div>

    {#if isLoading}
      <!-- Skeleton state -->
      <Card>
        <CardContent class="p-0">
          <div class="divide-y">
            {#each { length: 8 } as _}
              <div class="flex items-center gap-4 px-6 py-4 animate-pulse">
                <div class="flex-1 space-y-2">
                  <div class="h-4 w-64 rounded bg-muted"></div>
                  <div class="h-3 w-32 rounded bg-muted"></div>
                </div>
                <div class="h-5 w-20 rounded bg-muted"></div>
                <div class="h-5 w-16 rounded bg-muted"></div>
                <div class="h-4 w-8 rounded bg-muted"></div>
              </div>
            {/each}
          </div>
        </CardContent>
      </Card>

    {:else if isError}
      <!-- Error state -->
      <p class="text-destructive">Error loading features: {errorMessage}</p>

    {:else if displayedFeatures.length === 0}
      <!-- Empty state -->
      <div class="flex min-h-48 items-center justify-center text-muted-foreground">
        No features found
      </div>

    {:else}
      <!-- Data table -->
      <Card>
        <CardContent class="p-0">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead class="min-w-80">Description</TableHead>
                <TableHead>Project</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Category</TableHead>
                <TableHead>Phase</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {#each displayedFeatures as feature (feature._id)}
                <TableRow>
                  <!-- Description -->
                  <TableCell>
                    <span class="line-clamp-2 text-sm">{feature.description}</span>
                  </TableCell>

                  <!-- Project (source alias or project_id fallback) -->
                  <TableCell>
                    <span class="text-sm text-muted-foreground">
                      {feature._sourceAlias || feature.project_id}
                    </span>
                  </TableCell>

                  <!-- Status badge -->
                  <TableCell>
                    <Badge variant={featureStatusVariant(feature.status)}>
                      {STATUS_LABELS[feature.status] ?? feature.status}
                    </Badge>
                  </TableCell>

                  <!-- Category badge (outline) -->
                  <TableCell>
                    <Badge variant="outline">{feature.category}</Badge>
                  </TableCell>

                  <!-- Phase -->
                  <TableCell class="tabular-nums">
                    {feature.phase}
                  </TableCell>
                </TableRow>
              {/each}
            </TableBody>
          </Table>
        </CardContent>
      </Card>

      <!-- Pagination controls -->
      <div class="mt-4 flex items-center justify-between">
        <Button
          variant="outline"
          size="sm"
          disabled={!prevPageAvailable}
          onclick={() => {
            currentPage -= 1;
          }}
        >
          Previous
        </Button>

        <span class="text-sm text-muted-foreground">Page {currentPage + 1}</span>

        <Button
          variant="outline"
          size="sm"
          disabled={!nextPageAvailable}
          onclick={() => {
            currentPage += 1;
          }}
        >
          Next
        </Button>
      </div>
    {/if}
  </div>
</div>
