import { beforeEach, describe, expect, it } from "vitest";
import { clearPreferences, getRefreshMinutes, saveRefreshMinutes } from "./preferences";

describe("preferences", () => {
  beforeEach(() => window.localStorage.clear());

  it("defaults auto-refresh to off and persists the choice", () => {
    expect(getRefreshMinutes()).toBe(0);

    saveRefreshMinutes(30);
    expect(getRefreshMinutes()).toBe(30);

    saveRefreshMinutes(0);
    expect(getRefreshMinutes()).toBe(0);
  });

  it("clears appearance and refresh preferences", () => {
    for (const key of ["theme", "accent", "mastodonInstance", "refreshMinutes"]) {
      window.localStorage.setItem(key, "value");
    }

    clearPreferences();

    for (const key of ["theme", "accent", "mastodonInstance", "refreshMinutes"]) {
      expect(window.localStorage.getItem(key)).toBeNull();
    }
  });
});
