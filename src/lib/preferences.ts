export type RefreshMinutes = 0 | 15 | 30 | 60;

const REFRESH_KEY = "refreshMinutes";
const SIDEBAR_KEY = "sidebarWidth";
const HIDE_READ_KEY = "hideRead";
const APPEARANCE_KEYS = [
  "theme",
  "accent",
  "mastodonInstance",
  REFRESH_KEY,
  SIDEBAR_KEY,
  HIDE_READ_KEY,
];

export function getHideRead(): boolean {
  return window.localStorage.getItem(HIDE_READ_KEY) === "true";
}

export function saveHideRead(value: boolean): void {
  window.localStorage.setItem(HIDE_READ_KEY, String(value));
}

export const MIN_SIDEBAR_WIDTH = 200;
export const MAX_SIDEBAR_WIDTH = 520;
export const DEFAULT_SIDEBAR_WIDTH = 264;

export function clampSidebarWidth(width: number): number {
  return Math.min(MAX_SIDEBAR_WIDTH, Math.max(MIN_SIDEBAR_WIDTH, Math.round(width)));
}

export function getSidebarWidth(): number {
  const stored = Number(window.localStorage.getItem(SIDEBAR_KEY));
  return Number.isFinite(stored) && stored > 0
    ? clampSidebarWidth(stored)
    : DEFAULT_SIDEBAR_WIDTH;
}

export function saveSidebarWidth(width: number): void {
  window.localStorage.setItem(SIDEBAR_KEY, String(clampSidebarWidth(width)));
}

export function getRefreshMinutes(): RefreshMinutes {
  const stored = Number(window.localStorage.getItem(REFRESH_KEY));
  return stored === 15 || stored === 30 || stored === 60 ? stored : 0;
}

export function saveRefreshMinutes(minutes: RefreshMinutes): void {
  window.localStorage.setItem(REFRESH_KEY, String(minutes));
}

/// Used when the user wipes the database before moving the app elsewhere.
export function clearPreferences(): void {
  for (const key of APPEARANCE_KEYS) {
    window.localStorage.removeItem(key);
  }
}
