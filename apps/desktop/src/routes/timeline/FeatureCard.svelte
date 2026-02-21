<script lang="ts">
  import type { AggregatedFeature } from '$lib/backend/types.js';
  import { Card, CardContent } from '$lib/components/ui/card/index.js';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import { featureStatusColorClass } from './timeline-logic.js';
  import { featureStatusVariant } from '../projects/projects-logic.js';

  interface Props {
    feature: AggregatedFeature;
    compact?: boolean;
  }

  const { feature, compact = false }: Props = $props();

  const truncatedDescription = $derived(
    feature.description.length > 60
      ? feature.description.slice(0, 60) + '…'
      : feature.description
  );

  const statusDotClass = $derived(featureStatusColorClass(feature.status));
</script>

{#if compact}
  <!-- Compact pill mode -->
  <span
    class="inline-flex items-center gap-1 rounded-full border border-border bg-card px-2 py-0.5 text-[11px]"
    title={feature.description}
  >
    <span class="h-1.5 w-1.5 rounded-full {statusDotClass.replace('text-', 'bg-')} shrink-0"></span>
    <span class="max-w-[120px] truncate text-card-foreground">{truncatedDescription}</span>
  </span>
{:else}
  <!-- Full card mode -->
  <Card class="hover:shadow-sm transition-shadow">
    <CardContent class="p-3">
      <p class="text-sm text-card-foreground line-clamp-2 mb-2">{feature.description}</p>
      <div class="flex flex-wrap items-center gap-1">
        <Badge variant={featureStatusVariant(feature.status)} class="text-[10px]">
          {feature.status.replace('_', ' ')}
        </Badge>
        <Badge variant="outline" class="text-[10px]">{feature.category}</Badge>
        {#if feature.phase}
          <span class="text-[10px] text-muted-foreground">Phase {feature.phase}</span>
        {/if}
      </div>
    </CardContent>
  </Card>
{/if}
