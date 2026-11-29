import { useCallback, useEffect, useState } from "react";

export type AccentChoice =
  | "teal"
  | "blue"
  | "indigo"
  | "violet"
  | "rose"
  | "red"
  | "orange"
  | "green";

export const ACCENTS: { id: AccentChoice; label: string }[] = [
  { id: "teal", label: "Teal" },
  { id: "blue", label: "Blue" },
  { id: "indigo", label: "Indigo" },
  { id: "violet", label: "Violet" },
  { id: "rose", label: "Rose" },
  { id: "red", label: "Red" },
  { id: "orange", label: "Orange" },
  { id: "green", label: "Green" },
];

const STORAGE_KEY = "accent";
const DEFAULT_ACCENT: AccentChoice = "teal";

function isAccent(value: string | null): value is AccentChoice {
  return ACCENTS.some((accent) => accent.id === value);
}

export function getStoredAccent(): AccentChoice {
  const stored = window.localStorage.getItem(STORAGE_KEY);
  return isAccent(stored) ? stored : DEFAULT_ACCENT;
}

export function applyAccent(accent: AccentChoice): void {
  document.documentElement.dataset.accent = accent;
}

export function initAccent(): void {
  applyAccent(getStoredAccent());
}

export function useAccent(): { accent: AccentChoice; setAccent: (accent: AccentChoice) => void } {
  const [accent, setAccentState] = useState<AccentChoice>(() => getStoredAccent());

  useEffect(() => {
    applyAccent(accent);
    window.localStorage.setItem(STORAGE_KEY, accent);
  }, [accent]);

  const setAccent = useCallback((next: AccentChoice) => setAccentState(next), []);

  return { accent, setAccent };
}
