import { beforeEach, describe, expect, it } from "vitest";
import { acceptEula, EULA_KEY, EULA_VERSION, hasAcceptedEula } from "./eula";

describe("EULA acceptance", () => {
  beforeEach(() => window.localStorage.clear());

  it("starts unaccepted and records the accepted version", () => {
    expect(hasAcceptedEula()).toBe(false);

    acceptEula();
    expect(hasAcceptedEula()).toBe(true);

    const stored = JSON.parse(window.localStorage.getItem(EULA_KEY) ?? "{}");
    expect(stored.version).toBe(EULA_VERSION);
    expect(typeof stored.acceptedAt).toBe("number");
  });

  it("rejects malformed or stale acceptance records", () => {
    window.localStorage.setItem(EULA_KEY, "not json");
    expect(hasAcceptedEula()).toBe(false);

    window.localStorage.setItem(EULA_KEY, JSON.stringify({ version: "0", acceptedAt: 1 }));
    expect(hasAcceptedEula()).toBe(false);
  });
});
