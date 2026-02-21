<script lang="ts">
  import type { ActivityItem } from '$lib/backend/types.js';
  import CommitDot from './CommitDot.svelte';
  import HandoffMarker from './HandoffMarker.svelte';
  import ErrorIndicator from './ErrorIndicator.svelte';
  import QualityIndicator from './QualityIndicator.svelte';

  interface Props {
    item: ActivityItem;
  }

  const { item }: Props = $props();
</script>

{#if item._kind === 'commit'}
  <CommitDot commit={item} />
{:else if item._kind === 'handoff'}
  <HandoffMarker handoff={item} />
{:else if item._kind === 'feature_error'}
  <ErrorIndicator error={item} />
{:else if item._kind === 'quality_reflection'}
  <QualityIndicator reflection={item} />
{/if}
<!-- 'session' and 'feature' kinds are intentionally ignored -->
