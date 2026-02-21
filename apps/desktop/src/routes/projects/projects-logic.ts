import type { AggregatedFeature, FeatureStatus } from '$lib/backend/types.js';

// ===================
// ProjectStats
// ===================

export interface ProjectStats {
  total: number;
  passed: number;
  inProgress: number;
  failed: number;
  blocked: number;
  archived: number;
}

// ===================
// progressPct
// ===================
// Returns 0-100 integer. Excludes archived features from the denominator so
// that archiving a feature does not penalise the progress percentage.
// Uses Math.max(..., 1) to avoid division by zero when all features are
// archived (or total is 0).

export function progressPct(stats: ProjectStats): number {
  return Math.round((stats.passed / Math.max(stats.total - stats.archived, 1)) * 100);
}

// ===================
// featureStatusVariant
// ===================
// Maps a FeatureStatus (or arbitrary string) to one of the four shadcn Badge
// variant strings used in the projects table.

export function featureStatusVariant(
  status: string
): 'default' | 'secondary' | 'destructive' | 'outline' {
  switch (status) {
    case 'passed':
      return 'default';
    case 'failed':
    case 'blocked':
      return 'destructive';
    case 'in_progress':
      return 'secondary';
    case 'archived':
      return 'outline';
    default:
      return 'outline';
  }
}

// ===================
// buildFeatureStatsByProject
// ===================
// Pure grouping logic extracted from the $derived.by() block in +page.svelte.
// Given a flat array of AggregatedFeature, returns a Map<projectId, ProjectStats>.

export function buildFeatureStatsByProject(
  features: Pick<AggregatedFeature, '_projectId' | 'status'>[]
): Map<string, ProjectStats> {
  const map = new Map<string, ProjectStats>();
  for (const feature of features) {
    const key = feature._projectId;
    if (!map.has(key)) {
      map.set(key, { total: 0, passed: 0, inProgress: 0, failed: 0, blocked: 0, archived: 0 });
    }
    const stats = map.get(key)!;
    stats.total += 1;
    if (feature.status === 'passed') stats.passed += 1;
    else if (feature.status === 'in_progress') stats.inProgress += 1;
    else if (feature.status === 'failed') stats.failed += 1;
    else if (feature.status === 'blocked') stats.blocked += 1;
    else if (feature.status === 'archived') stats.archived += 1;
  }
  return map;
}
