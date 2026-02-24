<script lang="ts">
  import { createProjectsQuery, createFeaturesQuery } from '$lib/query/hooks.js';
  import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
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
  import {
    progressPct,
    featureStatusVariant,
    buildFeatureStatsByProject,
    type ProjectStats,
  } from './projects-logic.js';
  import { buildProjectDetailHref } from './project-detail-logic.js';

  const projectsQuery = createProjectsQuery({});
  const featuresQuery = createFeaturesQuery({ includeArchived: true });

  // Aggregate feature counts per project keyed by project._id
  const featureStatsByProject = $derived.by(() =>
    buildFeatureStatsByProject(featuresQuery.data ?? [])
  );

  const isLoading = $derived(projectsQuery.isPending || featuresQuery.isPending);
  const isError = $derived(projectsQuery.isError || featuresQuery.isError);
  const errorMessage = $derived(projectsQuery.error ?? featuresQuery.error);
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl">
    <h1 class="mb-6 text-2xl font-semibold tracking-tight">Projects</h1>

    {#if isLoading}
      <!-- Skeleton state -->
      <Card>
        <CardHeader>
          <CardTitle class="text-sm font-medium text-muted-foreground">Loading projects...</CardTitle>
        </CardHeader>
        <CardContent class="p-0">
          <div class="divide-y">
            {#each { length: 5 } as _}
              <div class="flex items-center gap-4 px-6 py-4 animate-pulse">
                <div class="flex-1 space-y-2">
                  <div class="h-4 w-40 rounded bg-muted"></div>
                  <div class="h-3 w-24 rounded bg-muted"></div>
                </div>
                <div class="h-5 w-16 rounded bg-muted"></div>
                <div class="h-4 w-8 rounded bg-muted"></div>
                <div class="flex-1 space-y-1">
                  <div class="h-2 w-full rounded bg-muted"></div>
                  <div class="h-3 w-8 rounded bg-muted"></div>
                </div>
                <div class="flex gap-1">
                  <div class="h-5 w-12 rounded bg-muted"></div>
                  <div class="h-5 w-12 rounded bg-muted"></div>
                </div>
              </div>
            {/each}
          </div>
        </CardContent>
      </Card>

    {:else if isError}
      <!-- Error state -->
      <p class="text-destructive">Error loading projects: {errorMessage}</p>

    {:else if !projectsQuery.data || projectsQuery.data.length === 0}
      <!-- Empty state -->
      <div class="flex min-h-48 items-center justify-center text-muted-foreground">
        No projects found
      </div>

    {:else}
      <!-- Data state -->
      <Card>
        <CardContent class="p-0">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Project</TableHead>
                <TableHead>Type</TableHead>
                <TableHead class="text-right">Features</TableHead>
                <TableHead class="min-w-40">Progress</TableHead>
                <TableHead>Active Issues</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {#each projectsQuery.data as project (project._id)}
                {@const stats = featureStatsByProject.get(project._id) ?? {
                  total: 0,
                  passed: 0,
                  inProgress: 0,
                  failed: 0,
                  blocked: 0,
                  archived: 0,
                }}
                {@const pct = progressPct(stats)}
                {@const hasActiveIssues = stats.inProgress > 0 || stats.failed > 0 || stats.blocked > 0}
                <TableRow>
                  <!-- Project name + source alias -->
                  <TableCell>
                    <div class="flex flex-col">
                      <a
                        href={buildProjectDetailHref(project._id)}
                        class="w-fit font-medium hover:underline"
                      >
                        {project.name}
                      </a>
                      <span class="text-xs text-muted-foreground">{project._sourceAlias}</span>
                    </div>
                  </TableCell>

                  <!-- Type badge -->
                  <TableCell>
                    <Badge variant="outline">{project.project_type}</Badge>
                  </TableCell>

                  <!-- Feature count -->
                  <TableCell class="text-right tabular-nums">
                    {stats.total}
                  </TableCell>

                  <!-- Progress bar + percentage -->
                  <TableCell>
                    <div class="flex items-center gap-2">
                      <div class="h-2 flex-1 overflow-hidden rounded-full bg-muted">
                        <div
                          class="h-full rounded-full bg-primary transition-all"
                          style="width: {pct}%"
                        ></div>
                      </div>
                      <span class="w-9 text-right text-xs tabular-nums text-muted-foreground">
                        {pct}%
                      </span>
                    </div>
                  </TableCell>

                  <!-- Active issues badges -->
                  <TableCell>
                    {#if hasActiveIssues}
                      <div class="flex flex-wrap gap-1">
                        {#if stats.inProgress > 0}
                          <Badge variant={featureStatusVariant('in_progress')}>
                            {stats.inProgress} active
                          </Badge>
                        {/if}
                        {#if stats.failed > 0}
                          <Badge variant={featureStatusVariant('failed')}>
                            {stats.failed} failed
                          </Badge>
                        {/if}
                        {#if stats.blocked > 0}
                          <Badge variant={featureStatusVariant('blocked')}>
                            {stats.blocked} blocked
                          </Badge>
                        {/if}
                      </div>
                    {:else}
                      <span class="text-muted-foreground">—</span>
                    {/if}
                  </TableCell>
                </TableRow>
              {/each}
            </TableBody>
          </Table>
        </CardContent>
      </Card>
    {/if}
  </div>
</div>
