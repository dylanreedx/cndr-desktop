<script lang="ts">
  import { renderMarkdown } from '$lib/markdown.js';

  let { content }: { content: string } = $props();
</script>

<div class="prose prose-sm dark:prose-invert max-w-none">
  {@html renderMarkdown(content)}
</div>
