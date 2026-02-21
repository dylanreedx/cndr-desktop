<script lang="ts">
  import './layout.css';
  import { onMount, onDestroy } from 'svelte';
  import { QueryClient, QueryClientProvider } from '@tanstack/svelte-query';
  import { setupDbChangedListener } from '$lib/query/invalidation.js';

  const queryClient = new QueryClient({
    defaultOptions: {
      queries: {
        staleTime: 30_000,
        retry: 1,
      },
    },
  });

  let unlisten: (() => void) | undefined;

  onMount(async () => {
    try {
      unlisten = await setupDbChangedListener(queryClient);
    } catch (e) {
      console.warn('Failed to set up db-changed listener:', e);
    }
  });

  onDestroy(() => {
    unlisten?.();
  });

  let { children } = $props();
</script>

<QueryClientProvider client={queryClient}>
  {@render children()}
</QueryClientProvider>
