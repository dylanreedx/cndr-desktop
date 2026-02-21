<script lang="ts">
  import { formatDistanceToNow } from 'date-fns';
  import { Badge } from '$lib/components/ui/badge/index.js';
  import type { ActivityItem } from '$lib/backend/types.js';

  let { item }: { item: ActivityItem } = $props();

  // Metadata lookup per kind
  const KIND_META: Record<string, { label: string; colorClass: string }> = {
    commit: { label: 'Commit', colorClass: 'bg-green-500' },
    handoff: { label: 'Handoff', colorClass: 'bg-blue-500' },
    feature_error: { label: 'Error', colorClass: 'bg-red-500' },
    quality_reflection: { label: 'Quality', colorClass: 'bg-amber-500' },
    session: { label: 'Session', colorClass: 'bg-purple-500' },
    feature: { label: 'Feature', colorClass: 'bg-sky-500' },
  };

  const meta = $derived(KIND_META[item._kind] ?? { label: item._kind, colorClass: 'bg-gray-400' });

  const primaryText = $derived((): string => {
    switch (item._kind) {
      case 'commit':
        return item.message ?? item.commit_hash;
      case 'handoff':
        return item.current_task ?? 'Session handoff';
      case 'feature_error':
        return item.error;
      case 'quality_reflection':
        return item.reflection_type.replace('_', ' ');
      case 'session':
        return `Session #${item.session_number} — ${item.status}`;
      case 'feature':
        return item.description;
      default:
        return '';
    }
  });

  const secondaryText = $derived((): string => {
    switch (item._kind) {
      case 'commit': {
        const files = item.files_changed ? JSON.parse(item.files_changed) : [];
        return files.length > 0 ? `${files.length} file${files.length !== 1 ? 's' : ''} changed` : '';
      }
      case 'handoff': {
        const steps = item.next_steps ? JSON.parse(item.next_steps) : [];
        return steps.length > 0 ? `${steps.length} next step${steps.length !== 1 ? 's' : ''}` : '';
      }
      case 'feature_error':
        return item.error_type.replace('_', ' ') + (item.attempt_number ? ` · attempt ${item.attempt_number}` : '');
      case 'quality_reflection': {
        const shortcuts = item.shortcuts_taken ? JSON.parse(item.shortcuts_taken) : [];
        const debt = item.technical_debt ? JSON.parse(item.technical_debt) : [];
        const parts: string[] = [];
        if (shortcuts.length > 0) parts.push(`${shortcuts.length} shortcut${shortcuts.length !== 1 ? 's' : ''}`);
        if (debt.length > 0) parts.push(`${debt.length} debt item${debt.length !== 1 ? 's' : ''}`);
        return parts.join(' · ');
      }
      case 'session':
        return item.progress_notes ?? '';
      case 'feature':
        return `${item.status} · phase ${item.phase}`;
      default:
        return '';
    }
  });

  const timestamp = $derived((): number => {
    switch (item._kind) {
      case 'commit':
        return item.created_at;
      case 'handoff':
        return item.created_at;
      case 'feature_error':
        return item.created_at;
      case 'quality_reflection':
        return item.created_at;
      case 'session':
        return item.started_at ?? 0;
      case 'feature':
        return item.updated_at ?? 0;
      default:
        return 0;
    }
  });

  const relativeTime = $derived((): string => {
    const ts = timestamp();
    if (!ts) return '';
    // Timestamps from Rust are Unix seconds; convert to ms
    return formatDistanceToNow(new Date(ts * 1000), { addSuffix: true });
  });
</script>

<div class="flex items-start gap-3 border-b px-4 py-3 last:border-b-0">
  <!-- Colored dot -->
  <div class="mt-1.5 h-2 w-2 shrink-0 rounded-full {meta.colorClass}"></div>

  <!-- Content -->
  <div class="min-w-0 flex-1">
    <div class="mb-0.5 flex items-center gap-2">
      <Badge variant="outline" class="text-xs">{meta.label}</Badge>
      <span class="truncate text-xs text-muted-foreground">{item._sourceAlias}</span>
    </div>
    <p class="line-clamp-2 text-sm leading-snug">{primaryText()}</p>
    {#if secondaryText()}
      <p class="mt-0.5 text-xs text-muted-foreground">{secondaryText()}</p>
    {/if}
  </div>

  <!-- Relative time -->
  {#if relativeTime()}
    <span class="mt-0.5 shrink-0 text-xs text-muted-foreground">{relativeTime()}</span>
  {/if}
</div>
