<script lang="ts">
  import { page } from '$app/stores';
  import { formatDistanceToNow } from 'date-fns';
  import FeedCard from '$lib/components/FeedCard.svelte';
  import {
    createActivityFeedQuery,
    createFeaturesQuery,
    createProjectsQuery,
    createSessionsQuery,
  } from '$lib/query/hooks.js';
  import type { ActivityItem } from '$lib/backend/types.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { Button } from '$lib/components/ui/button/index.js';
  import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card/index.js';
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from '$lib/components/ui/table/index.js';
  import { featureStatusVariant, progressPct } from '../projects-logic.js';
  import {
    buildProjectDetailFilters,
    buildProjectDetailPageState,
    buildProjectFeatureStats,
    decodeProjectRouteId,
    findProjectById,
  } from '../project-detail-logic.js';

  const INVALID_PROJECT_ID = '__invalid_project_id__';

  const projectsQuery = createProjectsQuery({});

  const routeProjectId = $derived(decodeProjectRouteId($page.params.id));
  const queryProjectId = $derived(routeProjectId ?? INVALID_PROJECT_ID);
  const detailFilters = $derived(buildProjectDetailFilters(queryProjectId));
  const project = $derived(findProjectById(projectsQuery.data, routeProjectId));

  const featuresQuery = createFeaturesQuery({
    get projectId() {
      return detailFilters.features.projectId;
    },
    get includeArchived() {
      return detailFilters.features.includeArchived;
    },
    get limit() {
      return detailFilters.features.limit;
    },
  });

  const sessionsQuery = createSessionsQuery({
    get projectId() {
      return detailFilters.sessions.projectId;
    },
    get limit() {
      return detailFilters.sessions.limit;
    },
  });

  let activityCursor = $state<string | null>(null);
  let activityItems = $state<ActivityItem[]>([]);

  const activityQuery = createActivityFeedQuery({
    get projectId() {
      return detailFilters.activity.projectId;
    },
    get limit() {
      return detailFilters.activity.limit;
    },
    get cursor() {
      return activityCursor ?? undefined;
    },
  });

  $effect(() => {
    const data = activityQuery.data;
    if (!data) return;

    if (activityCursor === null) {
      activityItems = data.items;
      return;
    }

    const existingIds = new Set(activityItems.map((item) => item._id));
    const newItems = data.items.filter((item) => !existingIds.has(item._id));
    activityItems = [...activityItems, ...newItems];
  });

  $effect(() => {
    void queryProjectId;
    activityCursor = null;
    activityItems = [];
  });

  const pageState = $derived(
    buildProjectDetailPageState({
      projectsPending: projectsQuery.isPending,
      projectsError: projectsQuery.isError,
      projectId: routeProjectId,
      project,
    })
  );

  const featureStats = $derived(buildProjectFeatureStats(featuresQuery.data ?? []));
  const progress = $derived(progressPct(featureStats));
  const hasActiveIssues = $derived(
    featureStats.inProgress > 0 || featureStats.failed > 0 || featureStats.blocked > 0
  );

  const sortedSessions = $derived.by(() =>
    [...(sessionsQuery.data ?? [])].sort((a, b) => (b.started_at ?? 0) - (a.started_at ?? 0))
  );

  const dependencyProjects = $derived.by(() => {
    if (!project?.depends_on) return [] as string[];
    try {
      const parsed = JSON.parse(project.depends_on);
      return Array.isArray(parsed) ? parsed.filter((value): value is string => typeof value === 'string') : [];
    } catch {
      return [] as string[];
    }
  });

  const activityHasMore = $derived(activityQuery.data?.hasMore ?? false);

  function formatRelative(ts: number | null): string {
    if (!ts) return 'Unknown';
    return formatDistanceToNow(new Date(ts * 1000), { addSuffix: true });
  }

  function formatFeatureStatus(status: string): string {
    return status.replace('_', ' ');
  }

  function formatSessionStatus(status: string): string {
    return status.replace('_', ' ');
  }

  function loadMoreActivity() {
    const nextCursor = activityQuery.data?.nextCursor;
    if (nextCursor) {
      activityCursor = nextCursor;
    }
  }
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl space-y-6">
    <div class="flex items-center justify-between gap-3">
      <a href="/projects" class="text-sm text-muted-foreground hover:text-foreground">&larr; Back to projects</a>
      {#if project}
        <Badge variant="outline">{project.project_type}</Badge>
      {/if}
    </div>

    {#if pageState === 'loading'}
      <Card>
        <CardHeader>
          <CardTitle>Loading project...</CardTitle>
        </CardHeader>
        <CardContent class="space-y-3">
          <div class="h-4 w-1/3 rounded bg-muted animate-pulse"></div>
          <div class="h-3 w-2/3 rounded bg-muted animate-pulse"></div>
          <div class="h-20 rounded bg-muted animate-pulse"></div>
        </CardContent>
      </Card>

    {:else if pageState === 'error'}
      <Card>
        <CardHeader>
          <CardTitle class="text-destructive">Failed to load project</CardTitle>
        </CardHeader>
        <CardContent>
          <p class="text-sm text-muted-foreground">{projectsQuery.error}</p>
        </CardContent>
      </Card>

    {:else if pageState === 'not_found'}
      <Card>
        <CardHeader>
          <CardTitle>Project not found</CardTitle>
          <CardDescription>
            No project matched this route id.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <a href="/projects" class="text-sm text-primary hover:underline">Return to projects list</a>
        </CardContent>
      </Card>

    {:else if project}
      <Card>
        <CardHeader>
          <CardTitle>{project.name}</CardTitle>
          <CardDescription>
            <span class="font-medium">{project._sourceAlias}</span>
            <span class="mx-2 text-muted-foreground">•</span>
            <span>{project._id}</span>
          </CardDescription>
        </CardHeader>
        <CardContent class="grid gap-4 md:grid-cols-3">
          <div>
            <p class="text-xs uppercase tracking-wide text-muted-foreground">Workspace</p>
            <p class="mt-1 text-sm">{project.workspace_path ?? 'Not configured'}</p>
          </div>
          <div>
            <p class="text-xs uppercase tracking-wide text-muted-foreground">Dependencies</p>
            {#if dependencyProjects.length > 0}
              <p class="mt-1 text-sm">{dependencyProjects.join(', ')}</p>
            {:else}
              <p class="mt-1 text-sm text-muted-foreground">None</p>
            {/if}
          </div>
          <div>
            <p class="text-xs uppercase tracking-wide text-muted-foreground">Ready threshold</p>
            <p class="mt-1 text-sm">{project.ready_threshold}%</p>
          </div>
        </CardContent>
      </Card>

      <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <Card>
          <CardHeader class="pb-2">
            <CardTitle class="text-sm font-medium text-muted-foreground">Total features</CardTitle>
          </CardHeader>
          <CardContent class="text-2xl font-semibold tabular-nums">{featureStats.total}</CardContent>
        </Card>

        <Card>
          <CardHeader class="pb-2">
            <CardTitle class="text-sm font-medium text-muted-foreground">Progress</CardTitle>
          </CardHeader>
          <CardContent class="space-y-2">
            <div class="h-2 overflow-hidden rounded-full bg-muted">
              <div class="h-full rounded-full bg-primary transition-all" style="width: {progress}%"></div>
            </div>
            <p class="text-sm tabular-nums">{progress}% complete</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader class="pb-2">
            <CardTitle class="text-sm font-medium text-muted-foreground">Passed</CardTitle>
          </CardHeader>
          <CardContent class="text-2xl font-semibold tabular-nums">{featureStats.passed}</CardContent>
        </Card>

        <Card>
          <CardHeader class="pb-2">
            <CardTitle class="text-sm font-medium text-muted-foreground">Active issues</CardTitle>
          </CardHeader>
          <CardContent class="space-y-2">
            {#if hasActiveIssues}
              <div class="flex flex-wrap gap-1">
                {#if featureStats.inProgress > 0}
                  <Badge variant={featureStatusVariant('in_progress')}>
                    {featureStats.inProgress} active
                  </Badge>
                {/if}
                {#if featureStats.failed > 0}
                  <Badge variant={featureStatusVariant('failed')}>
                    {featureStats.failed} failed
                  </Badge>
                {/if}
                {#if featureStats.blocked > 0}
                  <Badge variant={featureStatusVariant('blocked')}>
                    {featureStats.blocked} blocked
                  </Badge>
                {/if}
              </div>
            {:else}
              <p class="text-sm text-muted-foreground">No active issues</p>
            {/if}
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Features</CardTitle>
          <CardDescription>Recent feature health for this project</CardDescription>
        </CardHeader>
        <CardContent class="p-0">
          {#if featuresQuery.isPending}
            <div class="space-y-2 px-6 py-5">
              {#each { length: 4 } as _}
                <div class="h-6 w-full rounded bg-muted animate-pulse"></div>
              {/each}
            </div>
          {:else if featuresQuery.isError}
            <div class="px-6 py-5 text-sm text-destructive">
              Failed to load features: {featuresQuery.error}
            </div>
          {:else if !featuresQuery.data || featuresQuery.data.length === 0}
            <div class="px-6 py-5 text-sm text-muted-foreground">No features yet for this project.</div>
          {:else}
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Feature</TableHead>
                  <TableHead>Category</TableHead>
                  <TableHead>Status</TableHead>
                  <TableHead class="text-right">Phase</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {#each featuresQuery.data as feature (feature._id)}
                  <TableRow>
                    <TableCell class="max-w-[460px]">
                      <p class="line-clamp-2">{feature.description}</p>
                    </TableCell>
                    <TableCell>{feature.category}</TableCell>
                    <TableCell>
                      <Badge variant={featureStatusVariant(feature.status)}>
                        {formatFeatureStatus(feature.status)}
                      </Badge>
                    </TableCell>
                    <TableCell class="text-right tabular-nums">{feature.phase}</TableCell>
                  </TableRow>
                {/each}
              </TableBody>
            </Table>
          {/if}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Sessions</CardTitle>
          <CardDescription>Recent sessions and progress updates</CardDescription>
        </CardHeader>
        <CardContent>
          {#if sessionsQuery.isPending}
            <div class="space-y-2">
              {#each { length: 4 } as _}
                <div class="h-8 w-full rounded bg-muted animate-pulse"></div>
              {/each}
            </div>
          {:else if sessionsQuery.isError}
            <p class="text-sm text-destructive">Failed to load sessions: {sessionsQuery.error}</p>
          {:else if sortedSessions.length === 0}
            <p class="text-sm text-muted-foreground">No sessions yet for this project.</p>
          {:else}
            <div class="space-y-2">
              {#each sortedSessions as session (session._id)}
                <div class="flex items-start justify-between gap-3 rounded-md border px-3 py-2">
                  <div class="min-w-0">
                    <p class="text-sm font-medium">Session #{session.session_number}</p>
                    <p class="text-xs text-muted-foreground line-clamp-1">
                      {session.progress_notes ?? 'No progress notes'}
                    </p>
                  </div>
                  <div class="text-right shrink-0">
                    <Badge variant="outline">{formatSessionStatus(session.status)}</Badge>
                    <p class="mt-1 text-xs text-muted-foreground">{formatRelative(session.started_at)}</p>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Activity</CardTitle>
          <CardDescription>Recent project-level activity feed</CardDescription>
        </CardHeader>
        <CardContent class="p-0">
          {#if activityQuery.isPending && activityItems.length === 0}
            <div class="space-y-3 px-4 py-4">
              {#each { length: 4 } as _}
                <div class="h-12 w-full rounded bg-muted animate-pulse"></div>
              {/each}
            </div>
          {:else if activityQuery.isError && activityItems.length === 0}
            <div class="px-4 py-4 text-sm text-destructive">
              Failed to load activity: {activityQuery.error}
            </div>
          {:else if activityItems.length === 0}
            <div class="px-4 py-4 text-sm text-muted-foreground">No activity for this project yet.</div>
          {:else}
            <div class="flex flex-col">
              {#each activityItems as item (item._id)}
                <FeedCard {item} />
              {/each}
            </div>
            {#if activityQuery.isError}
              <p class="px-4 py-2 text-xs text-destructive">
                Could not load more activity: {activityQuery.error}
              </p>
            {/if}
            {#if activityHasMore}
              <div class="p-4">
                <Button
                  variant="outline"
                  size="sm"
                  class="w-full"
                  onclick={loadMoreActivity}
                  disabled={activityQuery.isFetching}
                >
                  {activityQuery.isFetching ? 'Loading...' : 'Load more'}
                </Button>
              </div>
            {/if}
          {/if}
        </CardContent>
      </Card>
    {/if}
  </div>
</div>
