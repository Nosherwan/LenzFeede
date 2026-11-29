import { beforeEach, describe, expect, it } from "vitest";
import {
  clampSidebarWidth,
  clearPreferences,
  DEFAULT_SIDEBAR_WIDTH,
  getHideRead,
  getRefreshMinutes,
  getSidebarWidth,
  MAX_SIDEBAR_WIDTH,
  MIN_SIDEBAR_WIDTH,
  saveHideRead,
  saveRefreshMinutes,
  saveSidebarWidth,
} from "./preferences";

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
    for (const key of ["theme", "accent", "mastodonInstance", "refreshMinutes", "sidebarWidth", "hideRead"]) {
      window.localStorage.setItem(key, "value");
    }

    clearPreferences();

    for (const key of ["theme", "accent", "mastodonInstance", "refreshMinutes", "sidebarWidth", "hideRead"]) {
      expect(window.localStorage.getItem(key)).toBeNull();
    }
  });

  it("clamps and persists the sidebar width", () => {
    expect(getSidebarWidth()).toBe(DEFAULT_SIDEBAR_WIDTH);

    saveSidebarWidth(9999);
    expect(getSidebarWidth()).toBe(MAX_SIDEBAR_WIDTH);

    saveSidebarWidth(10);
    expect(getSidebarWidth()).toBe(MIN_SIDEBAR_WIDTH);
    expect(clampSidebarWidth(300.4)).toBe(300);
  });

  it("persists the hide-read choice", () => {
    expect(getHideRead()).toBe(false);

    saveHideRead(true);
    expect(getHideRead()).toBe(true);

    saveHideRead(false);
    expect(getHideRead()).toBe(false);
  });
});
