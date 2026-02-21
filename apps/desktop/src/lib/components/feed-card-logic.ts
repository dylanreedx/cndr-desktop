import type { ActivityItem } from '$lib/backend/types.js';

// ===================
// KIND_META
// ===================
// Exported so it can be tested and reused.

export const KIND_META: Record<string, { label: string; colorClass: string }> = {
  commit: { label: 'Commit', colorClass: 'bg-green-500' },
  handoff: { label: 'Handoff', colorClass: 'bg-blue-500' },
  feature_error: { label: 'Error', colorClass: 'bg-red-500' },
  quality_reflection: { label: 'Quality', colorClass: 'bg-amber-500' },
  session: { label: 'Session', colorClass: 'bg-purple-500' },
  feature: { label: 'Feature', colorClass: 'bg-sky-500' },
};

export const FALLBACK_META = { label: '', colorClass: 'bg-gray-400' };

// ===================
// getKindMeta
// ===================
// Returns label + colorClass for a given _kind string.
// Falls back to { label: kind, colorClass: 'bg-gray-400' } for unknown kinds.

export function getKindMeta(kind: string): { label: string; colorClass: string } {
  return KIND_META[kind] ?? { label: kind, colorClass: 'bg-gray-400' };
}

// ===================
// getPrimaryText
// ===================
// Returns the primary display text for an ActivityItem based on its _kind.

export function getPrimaryText(item: ActivityItem): string {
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
      return `Session #${item.session_number} \u2014 ${item.status}`;
    case 'feature':
      return item.description;
    default:
      return '';
  }
}

// ===================
// getSecondaryText
// ===================
// Returns the secondary (detail) display text for an ActivityItem.

export function getSecondaryText(item: ActivityItem): string {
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
      return item.error_type.replace('_', ' ') + (item.attempt_number ? ` \u00b7 attempt ${item.attempt_number}` : '');
    case 'quality_reflection': {
      const shortcuts = item.shortcuts_taken ? JSON.parse(item.shortcuts_taken) : [];
      const debt = item.technical_debt ? JSON.parse(item.technical_debt) : [];
      const parts: string[] = [];
      if (shortcuts.length > 0) parts.push(`${shortcuts.length} shortcut${shortcuts.length !== 1 ? 's' : ''}`);
      if (debt.length > 0) parts.push(`${debt.length} debt item${debt.length !== 1 ? 's' : ''}`);
      return parts.join(' \u00b7 ');
    }
    case 'session':
      return item.progress_notes ?? '';
    case 'feature':
      return `${item.status} \u00b7 phase ${item.phase}`;
    default:
      return '';
  }
}

// ===================
// getTimestamp
// ===================
// Returns the Unix-second timestamp for an ActivityItem (0 if not applicable).

export function getTimestamp(item: ActivityItem): number {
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
}
