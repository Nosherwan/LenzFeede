export const EULA_KEY = "eulaAcceptance";
// Bump when LICENSE.txt changes so every user must agree again.
export const EULA_VERSION = "1";

interface Acceptance {
  version: string;
  acceptedAt: number;
}

export function hasAcceptedEula(): boolean {
  try {
    const raw = window.localStorage.getItem(EULA_KEY);
    if (raw === null) {
      return false;
    }
    const parsed = JSON.parse(raw) as Partial<Acceptance>;
    return parsed.version === EULA_VERSION && typeof parsed.acceptedAt === "number";
  } catch {
    return false;
  }
}

export function acceptEula(): void {
  const acceptance: Acceptance = { version: EULA_VERSION, acceptedAt: Date.now() };
  window.localStorage.setItem(EULA_KEY, JSON.stringify(acceptance));
}
