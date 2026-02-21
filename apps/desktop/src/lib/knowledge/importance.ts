export type ImportanceLevel = 'low' | 'medium' | 'high' | 'critical';

export function getImportanceLevel(score: number): ImportanceLevel {
  if (score < 0.3) return 'low';
  if (score < 0.6) return 'medium';
  if (score < 0.8) return 'high';
  return 'critical';
}

export function getImportanceColor(level: ImportanceLevel): string {
  switch (level) {
    case 'critical':
      return 'text-red-500';
    case 'high':
      return 'text-orange-500';
    case 'medium':
      return 'text-yellow-500';
    case 'low':
      return 'text-muted-foreground';
  }
}
