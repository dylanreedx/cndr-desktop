import type { Theme } from '$lib/backend/types.js';

let mediaQuery: MediaQueryList | null = null;
let mediaListener: ((e: MediaQueryListEvent) => void) | null = null;

function applyDark(dark: boolean): void {
  if (dark) {
    document.documentElement.classList.add('dark');
  } else {
    document.documentElement.classList.remove('dark');
  }
}

export function applyTheme(theme: Theme): void {
  // Remove existing system listener if any
  if (mediaQuery && mediaListener) {
    mediaQuery.removeEventListener('change', mediaListener);
    mediaQuery = null;
    mediaListener = null;
  }

  if (theme === 'dark') {
    applyDark(true);
  } else if (theme === 'light') {
    applyDark(false);
  } else {
    // system
    mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
    applyDark(mediaQuery.matches);
    mediaListener = (e: MediaQueryListEvent) => applyDark(e.matches);
    mediaQuery.addEventListener('change', mediaListener);
  }
}

export function cleanupTheme(): void {
  if (mediaQuery && mediaListener) {
    mediaQuery.removeEventListener('change', mediaListener);
    mediaQuery = null;
    mediaListener = null;
  }
}
