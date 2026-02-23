<script lang="ts">
  import './layout.css';
  import { onMount, onDestroy } from 'svelte';
  import { QueryClient, QueryClientProvider } from '@tanstack/svelte-query';
  import { setupDbChangedListener } from '$lib/query/invalidation.js';
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { listen } from '@tauri-apps/api/event';
  import { createStatsQuery, createRescanDatabasesMutation, createConfigQuery } from '$lib/query/hooks.js';
  import CommandPalette from '$lib/components/CommandPalette.svelte';
  import { toggleCommandPalette } from '$lib/stores/command-palette.svelte.js';
  import { applyTheme, cleanupTheme } from '$lib/stores/theme.svelte.js';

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
    cleanupTheme();
  });

  let { children } = $props();

  const statsQuery = createStatsQuery();
  const rescanMutation = createRescanDatabasesMutation();
  const configQuery = createConfigQuery();

  $effect(() => {
    applyTheme(configQuery.data?.theme ?? 'system');
  });

  function isActive(href: string): boolean {
    const pathname = $page.url.pathname;
    if (href === '/') {
      return pathname === '/';
    }
    return pathname.startsWith(href);
  }

  const navItems = [
    {
      href: '/',
      label: 'Home',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="m2.25 12 8.954-8.955c.44-.439 1.152-.439 1.591 0L21.75 12M4.5 9.75v10.125c0 .621.504 1.125 1.125 1.125H9.75v-4.875c0-.621.504-1.125 1.125-1.125h2.25c.621 0 1.125.504 1.125 1.125V21h4.125c.621 0 1.125-.504 1.125-1.125V9.75M8.25 21h8.25" /></svg>`,
    },
    {
      href: '/projects',
      label: 'Projects',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v8.25A2.25 2.25 0 0 0 4.5 16.5h15A2.25 2.25 0 0 0 21.75 14.25V9.75A2.25 2.25 0 0 0 19.5 7.5h-5.379a1.5 1.5 0 0 1-1.06-.44Z" /></svg>`,
    },
    {
      href: '/features',
      label: 'Features',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="m3.75 13.5 10.5-11.25L12 10.5h8.25L9.75 21.75 12 13.5H3.75Z" /></svg>`,
    },
    {
      href: '/memories',
      label: 'Memories',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="M17.593 3.322c1.1.128 1.907 1.077 1.907 2.185V21L12 17.25 4.5 21V5.507c0-1.108.806-2.057 1.907-2.185a48.507 48.507 0 0 1 11.186 0Z" /></svg>`,
    },
    {
      href: '/timeline',
      label: 'Timeline',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25H12" /></svg>`,
    },
    {
      href: '/graph',
      label: 'Graph',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="M12 21a9.004 9.004 0 0 0 8.716-6.747M12 21a9.004 9.004 0 0 1-8.716-6.747M12 21c2.485 0 4.5-4.03 4.5-9S14.485 3 12 3m0 18c-2.485 0-4.5-4.03-4.5-9S9.515 3 12 3m0 0a8.997 8.997 0 0 1 7.843 4.582M12 3a8.997 8.997 0 0 0-7.843 4.582m15.686 0A11.953 11.953 0 0 1 12 10.5c-2.998 0-5.74-1.1-7.843-2.918m15.686 0A8.959 8.959 0 0 1 21 12c0 .778-.099 1.533-.284 2.253M3 12a8.959 8.959 0 0 0 .284 2.253" /></svg>`,
    },
    {
      href: '/quality',
      label: 'Quality',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126ZM12 15.75h.007v.008H12v-.008Z" /></svg>`,
    },
    {
      href: '/settings',
      label: 'Settings',
      icon: `<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.75" stroke="currentColor" class="size-[18px]"><path stroke-linecap="round" stroke-linejoin="round" d="M9.594 3.94c.09-.542.56-.94 1.11-.94h2.593c.55 0 1.02.398 1.11.94l.213 1.281c.063.374.313.686.645.87.074.04.147.083.22.127.325.196.72.257 1.075.124l1.217-.456a1.125 1.125 0 0 1 1.37.49l1.296 2.247a1.125 1.125 0 0 1-.26 1.431l-1.003.827c-.293.241-.438.613-.43.992a7.723 7.723 0 0 1 0 .255c-.008.378.137.75.43.991l1.004.827c.424.35.534.955.26 1.43l-1.298 2.247a1.125 1.125 0 0 1-1.369.491l-1.217-.456c-.355-.133-.75-.072-1.076.124a6.47 6.47 0 0 1-.22.128c-.331.183-.581.495-.644.869l-.213 1.281c-.09.543-.56.94-1.11.94h-2.594c-.55 0-1.019-.398-1.11-.94l-.213-1.281c-.062-.374-.312-.686-.644-.87a6.52 6.52 0 0 1-.22-.127c-.325-.196-.72-.257-1.076-.124l-1.217.456a1.125 1.125 0 0 1-1.369-.49l-1.297-2.247a1.125 1.125 0 0 1 .26-1.431l1.004-.827c.292-.24.437-.613.43-.991a6.932 6.932 0 0 1 0-.255c.007-.38-.138-.751-.43-.992l-1.004-.827a1.125 1.125 0 0 1-.26-1.43l1.297-2.247a1.125 1.125 0 0 1 1.37-.491l1.216.456c.356.133.751.072 1.076-.124.072-.044.146-.086.22-.128.332-.183.582-.495.644-.869l.214-1.28Z" /><path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z" /></svg>`,
    },
  ];
</script>

<QueryClientProvider client={queryClient}>
  <CommandPalette />
  {#if ($page.url.pathname as string) !== '/setup'}
    <div class="flex h-screen overflow-hidden">
      <!-- Sidebar rail: w-14, flex-col, border-r, bg-sidebar -->
      <nav
        class="flex h-full w-14 shrink-0 flex-col items-center border-r border-sidebar-border bg-sidebar py-3"
        aria-label="Main navigation"
        data-tauri-drag-region
      >
        <!-- Logo mark at top -->
        <div
          class="mb-3 flex h-8 w-8 items-center justify-center rounded-lg bg-primary text-primary-foreground select-none"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            fill="none"
            viewBox="0 0 24 24"
            stroke-width="1.75"
            stroke="currentColor"
            class="size-[18px]"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              d="M15.59 14.37a6 6 0 0 1-5.84 7.38v-4.8m5.84-2.58a14.98 14.98 0 0 0 6.16-12.12A14.98 14.98 0 0 0 9.631 8.41m5.96 5.96a14.926 14.926 0 0 1-5.841 2.58m-.119-8.54a6 6 0 0 0-7.381 5.84h4.8m2.581-5.84a14.927 14.927 0 0 0-2.58 5.84m2.699 2.7c-.103.021-.207.041-.311.06a15.09 15.09 0 0 1-2.448-2.448 14.9 14.9 0 0 1 .06-.312m-2.24 2.39a4.493 4.493 0 0 0-1.757 4.306 4.493 4.493 0 0 0 4.306-1.758M16.5 9a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0Z"
            />
          </svg>
        </div>

        <!-- Nav links -->
        <div class="flex flex-1 flex-col items-center gap-1 px-2 w-full">
          {#each navItems as item}
            <a
              href={item.href}
              title={item.label}
              class="flex h-9 w-9 items-center justify-center rounded-md transition-colors
                     text-sidebar-foreground/60 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground
                     {isActive(item.href) ? 'bg-sidebar-accent text-sidebar-accent-foreground' : ''}"
            >
              {@html item.icon}
            </a>
          {/each}
        </div>

        <!-- Bottom: db count + rescan -->
        <div class="flex flex-col items-center gap-1 px-2 w-full">
          {#if statsQuery.data}
            <span
              class="font-accent text-[10px] leading-none text-sidebar-foreground/40 select-none"
              title="{statsQuery.data.databaseCount} databases connected"
            >
              {statsQuery.data.databaseCount}db
            </span>
          {:else}
            <span class="font-accent text-[10px] leading-none text-sidebar-foreground/20 select-none"
              >—</span
            >
          {/if}
          <button
            type="button"
            title="Rescan databases"
            onclick={() => rescanMutation.mutate()}
            disabled={rescanMutation.isPending}
            class="flex h-9 w-9 items-center justify-center rounded-md transition-colors
                   text-sidebar-foreground/60 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground
                   disabled:opacity-40 disabled:cursor-not-allowed"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              fill="none"
              viewBox="0 0 24 24"
              stroke-width="1.75"
              stroke="currentColor"
              class="size-[18px] {rescanMutation.isPending ? 'animate-spin' : ''}"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99"
              />
            </svg>
          </button>
        </div>
      </nav>

      <!-- Main content -->
      <main class="flex-1 overflow-y-auto bg-background">
        {@render children()}
      </main>
    </div>
  {:else}
    <!-- Setup: no sidebar -->
    {@render children()}
  {/if}
</QueryClientProvider>
