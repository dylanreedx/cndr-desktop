<script lang="ts">
  import { goto } from '$app/navigation';
  import { open } from '@tauri-apps/plugin-dialog';
  import {
    createCreateConfigMutation,
    createRescanDatabasesMutation,
    createDatabasesQuery,
  } from '$lib/query/hooks.js';
  import {
    Card,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card/index.js';
  import { Button } from '$lib/components/ui/button/index.js';

  type Step = 'welcome' | 'pick-dirs' | 'scanning' | 'done';

  let step = $state<Step>('welcome');
  let selectedPaths = $state<string[]>([]);
  let errorMessage = $state<string | null>(null);

  const createConfigMutation = createCreateConfigMutation();
  const rescanMutation = createRescanDatabasesMutation();
  const databasesQuery = createDatabasesQuery();

  async function pickDirectories() {
    const result = await open({ directory: true, multiple: true });
    if (result === null) return;
    const paths = Array.isArray(result) ? result : [result];
    for (const p of paths) {
      if (!selectedPaths.includes(p)) {
        selectedPaths = [...selectedPaths, p];
      }
    }
  }

  function removePath(path: string) {
    selectedPaths = selectedPaths.filter((p) => p !== path);
  }

  async function startScanning() {
    step = 'scanning';
    errorMessage = null;
    try {
      await createConfigMutation.mutateAsync(selectedPaths);
      await rescanMutation.mutateAsync();
      step = 'done';
    } catch (err) {
      errorMessage = typeof err === 'string' ? err : String(err);
      step = 'pick-dirs';
    }
  }

  function openDashboard() {
    goto('/');
  }
</script>

<main class="flex min-h-screen items-center justify-center bg-background p-6">
  <div class="w-full max-w-md">

    {#if step === 'welcome'}
      <Card>
        <CardHeader>
          <CardTitle>Welcome to Conductor Desktop</CardTitle>
          <CardDescription>
            Conductor helps you track your AI coding sessions, memories, and project progress
            across all your repositories. Let's get you set up in just a moment.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <p class="text-sm text-muted-foreground">
            You'll choose which directories to scan for Conductor databases. These are typically
            your project folders.
          </p>
        </CardContent>
        <CardFooter>
          <Button onclick={() => (step = 'pick-dirs')} class="w-full">Get started</Button>
        </CardFooter>
      </Card>

    {:else if step === 'pick-dirs'}
      <Card>
        <CardHeader>
          <CardTitle>Choose directories to scan</CardTitle>
          <CardDescription>
            Select the folders where your Conductor-managed projects live. Conductor will look
            for <code>.conductor/db.sqlite</code> files inside these directories.
          </CardDescription>
        </CardHeader>
        <CardContent class="space-y-4">
          {#if errorMessage}
            <p class="rounded-md bg-destructive/10 p-3 text-sm text-destructive">{errorMessage}</p>
          {/if}

          <Button variant="outline" onclick={pickDirectories} class="w-full">
            Add directory
          </Button>

          {#if selectedPaths.length > 0}
            <ul class="space-y-2">
              {#each selectedPaths as path (path)}
                <li class="flex items-center justify-between rounded-md border px-3 py-2">
                  <span class="truncate text-sm font-mono">{path}</span>
                  <Button
                    variant="ghost"
                    size="sm"
                    onclick={() => removePath(path)}
                    class="ml-2 shrink-0 text-muted-foreground hover:text-destructive"
                  >
                    Remove
                  </Button>
                </li>
              {/each}
            </ul>
          {:else}
            <p class="text-center text-sm text-muted-foreground">No directories selected yet.</p>
          {/if}
        </CardContent>
        <CardFooter>
          <Button
            onclick={startScanning}
            disabled={selectedPaths.length === 0}
            class="w-full"
          >
            Scan directories
          </Button>
        </CardFooter>
      </Card>

    {:else if step === 'scanning'}
      <Card>
        <CardHeader>
          <CardTitle>Setting up...</CardTitle>
          <CardDescription>Saving your configuration and scanning for databases.</CardDescription>
        </CardHeader>
        <CardContent class="flex flex-col items-center gap-4 py-6">
          <div
            class="h-8 w-8 animate-spin rounded-full border-4 border-muted border-t-primary"
          ></div>
          <p class="text-sm text-muted-foreground">Saving and scanning...</p>
        </CardContent>
      </Card>

    {:else if step === 'done'}
      <Card>
        <CardHeader>
          <CardTitle>All set!</CardTitle>
          <CardDescription>
            Conductor is configured and your databases have been scanned.
          </CardDescription>
        </CardHeader>
        <CardContent>
          {#if databasesQuery.data}
            <p class="text-sm text-muted-foreground">
              Found
              <span class="font-semibold text-foreground">{databasesQuery.data.length}</span>
              {databasesQuery.data.length === 1 ? 'database' : 'databases'}.
            </p>
          {:else}
            <p class="text-sm text-muted-foreground">Databases loaded.</p>
          {/if}
        </CardContent>
        <CardFooter>
          <Button onclick={openDashboard} class="w-full">Open dashboard</Button>
        </CardFooter>
      </Card>
    {/if}

  </div>
</main>
