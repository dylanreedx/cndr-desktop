<script lang="ts">
  import { Input } from '$lib/components/ui/input/index.js';
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from '$lib/components/ui/select/index.js';
  import type { GraphFilterState } from './graph-logic.js';
  import { ALL_MEMORY_TYPES, MEMORY_TYPE_LABELS } from './graph-logic.js';

  interface Props {
    filterState: GraphFilterState;
    nodeCount: number;
    onchange: (state: GraphFilterState) => void;
  }

  let { filterState, nodeCount, onchange }: Props = $props();

  const IMPORTANCE_OPTIONS = [
    { value: '0', label: 'Any importance' },
    { value: '0.3', label: '30%+' },
    { value: '0.5', label: '50%+' },
    { value: '0.7', label: '70%+' },
    { value: '0.8', label: '80%+ (high)' },
  ];

  function handleTypeChange(value: string) {
    onchange({ ...filterState, memoryType: value ?? '' });
  }

  function handleImportanceChange(value: string) {
    onchange({ ...filterState, minImportance: parseFloat(value ?? '0') });
  }

  function handleSearchInput(e: Event) {
    const target = e.currentTarget as HTMLInputElement;
    onchange({ ...filterState, searchQuery: target.value });
  }
</script>

<div class="flex h-full flex-col gap-4 p-4">
  <div class="flex items-center justify-between">
    <h2 class="text-sm font-semibold">Filters</h2>
    <span
      class="rounded-full bg-muted px-2 py-0.5 text-[10px] leading-none text-muted-foreground"
      title="{nodeCount} nodes visible"
    >
      {nodeCount}
    </span>
  </div>

  <!-- Memory type filter -->
  <div class="flex flex-col gap-1.5">
    <span class="text-xs font-medium text-muted-foreground">Memory type</span>
    <Select
      type="single"
      value={filterState.memoryType || undefined}
      onValueChange={handleTypeChange}
    >
      <SelectTrigger class="w-full text-xs">
        {filterState.memoryType
          ? (MEMORY_TYPE_LABELS[filterState.memoryType] ?? filterState.memoryType)
          : 'All types'}
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="">All types</SelectItem>
        {#each ALL_MEMORY_TYPES as type (type)}
          <SelectItem value={type}>{MEMORY_TYPE_LABELS[type]}</SelectItem>
        {/each}
      </SelectContent>
    </Select>
  </div>

  <!-- Min importance filter -->
  <div class="flex flex-col gap-1.5">
    <span class="text-xs font-medium text-muted-foreground">Min importance</span>
    <Select
      type="single"
      value={String(filterState.minImportance)}
      onValueChange={handleImportanceChange}
    >
      <SelectTrigger class="w-full text-xs">
        {IMPORTANCE_OPTIONS.find((o) => o.value === String(filterState.minImportance))?.label ??
          'Any importance'}
      </SelectTrigger>
      <SelectContent>
        {#each IMPORTANCE_OPTIONS as opt (opt.value)}
          <SelectItem value={opt.value}>{opt.label}</SelectItem>
        {/each}
      </SelectContent>
    </Select>
  </div>

  <!-- Search input -->
  <div class="flex flex-col gap-1.5">
    <span class="text-xs font-medium text-muted-foreground">Search</span>
    <Input
      type="search"
      placeholder="Filter nodes..."
      class="text-xs"
      value={filterState.searchQuery}
      oninput={handleSearchInput}
    />
  </div>
</div>
