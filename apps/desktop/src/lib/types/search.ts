import type { AggregatedProject, Feature, Memory, Session } from '$lib/backend/types.js';

export type SearchCategory = 'projects' | 'features' | 'memories' | 'sessions';

export type SearchResultItem =
  | { _category: 'projects'; data: AggregatedProject }
  | { _category: 'features'; data: Feature }
  | { _category: 'memories'; data: Memory }
  | { _category: 'sessions'; data: Session };
