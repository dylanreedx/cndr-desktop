let open = $state(false);
let selectedMemoryId = $state<string | null>(null);

export function isMemoryDialogOpen(): boolean {
  return open;
}

export function openMemoryDialog(memoryId: string): void {
  selectedMemoryId = memoryId;
  open = true;
}

export function closeMemoryDialog(): void {
  open = false;
  selectedMemoryId = null;
}

export function getSelectedMemoryId(): string | null {
  return selectedMemoryId;
}
