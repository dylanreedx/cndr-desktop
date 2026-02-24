<script lang="ts">
  import { goto } from '$app/navigation';
  import { createStatsQuery, createConfigQuery } from '$lib/query/hooks.js';
  import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card/index.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import ActivityFeed from '$lib/components/ActivityFeed.svelte';

  const statsQuery = createStatsQuery();
  const configQuery = createConfigQuery();

  $effect(() => {
    if (configQuery.isSuccess && configQuery.data?.scanPaths?.length === 0) {
      goto('/setup');
    }
  });

  // Badge variant mapping for feature statuses
  function featureStatusVariant(
    status: string
  ): 'default' | 'secondary' | 'destructive' | 'outline' {
    switch (status) {
      case 'passed':
        return 'default';
      case 'failed':
      case 'blocked':
        return 'destructive';
      case 'in_progress':
        return 'secondary';
      case 'archived':
        return 'outline';
      default:
        return 'outline';
    }
  }
</script>

<div class="min-h-full bg-background p-6">
  <div class="mx-auto max-w-6xl">
    <h1 class="mb-6 text-2xl font-semibold tracking-tight">Conductor Dashboard</h1>

    <div class="grid gap-6 lg:grid-cols-[1fr_320px] lg:items-start">
      <!-- Left column: stats cards -->
      <div class="min-w-0">
        {#if statsQuery.isPending}
          <p class="text-muted-foreground">Loading stats...</p>
        {:else if statsQuery.isError}
          <p class="text-destructive">Error loading stats: {statsQuery.error}</p>
        {:else if statsQuery.data}
          {@const stats = statsQuery.data}
          <div class="grid gap-4">

            <!-- Summary row -->
            <div class="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-3 xl:grid-cols-6">
              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium text-muted-foreground">Projects</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.totalProjects}</p>
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium text-muted-foreground">Features</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.totalFeatures}</p>
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium text-muted-foreground">Sessions</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.totalSessions}</p>
                  {#if stats.activeSessions > 0}
                    <p class="text-xs text-muted-foreground">{stats.activeSessions} active</p>
                  {/if}
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium text-muted-foreground">Memories</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.totalMemories}</p>
                  {#if stats.totalMemories > 0}
                    <p class="text-xs text-muted-foreground">
                      avg {stats.avgImportance.toFixed(2)} importance
                    </p>
                  {/if}
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium text-muted-foreground">Associations</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.totalAssociations}</p>
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium text-muted-foreground">Unresolved Issues</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.unresolvedIssues}</p>
                </CardContent>
              </Card>
            </div>

            <!-- Features by status + Memories by type + DB count row -->
            <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
              <!-- Features by Status -->
              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium">Features by Status</CardTitle>
                </CardHeader>
                <CardContent>
                  {#if Object.keys(stats.featuresByStatus).length === 0}
                    <p class="text-sm text-muted-foreground">No features</p>
                  {:else}
                    <div class="flex flex-wrap gap-2">
                      {#each Object.entries(stats.featuresByStatus) as [status, count]}
                        <div class="flex items-center gap-1">
                          <Badge variant={featureStatusVariant(status)}>{status}</Badge>
                          <span class="text-sm font-medium">{count}</span>
                        </div>
                      {/each}
                    </div>
                  {/if}
                </CardContent>
              </Card>

              <!-- Memories by Type -->
              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium">Memories by Type</CardTitle>
                </CardHeader>
                <CardContent>
                  {#if Object.keys(stats.memoriesByType).length === 0}
                    <p class="text-sm text-muted-foreground">No memories</p>
                  {:else}
                    <div class="flex flex-wrap gap-2">
                      {#each Object.entries(stats.memoriesByType) as [type, count]}
                        <div class="flex items-center gap-1">
                          <Badge variant="secondary">{type}</Badge>
                          <span class="text-sm font-medium">{count}</span>
                        </div>
                      {/each}
                    </div>
                  {/if}
                </CardContent>
              </Card>

              <!-- Database Count -->
              <Card>
                <CardHeader>
                  <CardTitle class="text-sm font-medium">Databases</CardTitle>
                </CardHeader>
                <CardContent>
                  <p class="text-2xl font-bold">{stats.databaseCount}</p>
                  <p class="text-xs text-muted-foreground">connected</p>
                </CardContent>
              </Card>
            </div>

          </div>
        {/if}
      </div>

      <!-- Right column: activity feed -->
      <div class="shrink-0 lg:self-start">
        <div class="overflow-hidden rounded-xl border bg-card lg:h-[calc(100vh-8rem)]">
          <ActivityFeed />
        </div>
      </div>
    </div>
  </div>
</div>
