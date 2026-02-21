let open = $state(false);
let search = $state('');

export function isCommandPaletteOpen(): boolean {
  return open;
}

export function setCommandPaletteOpen(value: boolean): void {
  open = value;
  if (!value) search = '';
}

export function toggleCommandPalette(): void {
  setCommandPaletteOpen(!open);
}

export function getCommandPaletteSearch(): string {
  return search;
}

export function setCommandPaletteSearch(value: string): void {
  search = value;
}
