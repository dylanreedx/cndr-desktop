<script lang="ts">
  import { onMount } from 'svelte';

  let ready = $state(false);

  onMount(() => {
    ready = true;
  });
</script>

<main>
  {#if ready}
    <h1>Conductor Desktop</h1>
    <p>Tauri v2 + SvelteKit 5 is running.</p>
  {/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100vh;
    font-family: system-ui, sans-serif;
  }

  h1 {
    font-size: 2rem;
    font-weight: 600;
    margin-bottom: 0.5rem;
  }

  p {
    color: #666;
  }
</style>
