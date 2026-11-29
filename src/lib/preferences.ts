export type RefreshMinutes = 0 | 15 | 30 | 60;

const REFRESH_KEY = "refreshMinutes";
const APPEARANCE_KEYS = ["theme", "accent", "mastodonInstance", REFRESH_KEY];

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
