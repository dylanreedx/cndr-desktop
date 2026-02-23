<script lang="ts">
  import './layout.css';
  import { onMount, onDestroy } from 'svelte';
  import { QueryClient, QueryClientProvider } from '@tanstack/svelte-query';
  import { setupDbChangedListener } from '$lib/query/invalidation.js';
  import { goto } from '$app/navigation';
  import { listen } from '@tauri-apps/api/event';
  import CommandPalette from '$lib/components/CommandPalette.svelte';
  import { toggleCommandPalette } from '$lib/stores/command-palette.svelte.js';
  import AppShell from './AppShell.svelte';

  const queryClient = new QueryClient({
    defaultOptions: {
      queries: {
        staleTime: 30_000,
        retry: 1,
      },
    },
  });

  let unlisten: (() => void) | undefined;
  let unlistenNavigate: (() => void) | undefined;

  function handleKeydown(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key === 'k') {
      e.preventDefault();
      toggleCommandPalette();
    }
  }

  onMount(async () => {
    try {
      unlisten = await setupDbChangedListener(queryClient);
    } catch (e) {
      console.warn('Failed to set up db-changed listener:', e);
    }
    try {
      unlistenNavigate = await listen<string>('conductor:navigate', (event) => {
        goto(event.payload);
      });
    } catch (e) {
      console.warn('Failed to set up navigate listener:', e);
    }
    document.addEventListener('keydown', handleKeydown);
  });

  onDestroy(() => {
    unlisten?.();
    unlistenNavigate?.();
    document.removeEventListener('keydown', handleKeydown);
  });

  let { children } = $props();
</script>

<QueryClientProvider client={queryClient}>
  <CommandPalette />
  <AppShell>
    {@render children()}
  </AppShell>
</QueryClientProvider>
