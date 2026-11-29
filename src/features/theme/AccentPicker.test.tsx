import { beforeEach, describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import AccentPicker from "./AccentPicker";

describe("AccentPicker", () => {
  beforeEach(() => {
    window.localStorage.clear();
    document.documentElement.removeAttribute("data-accent");
  });

  it("defaults to teal", () => {
    render(<AccentPicker />);

    expect(document.documentElement.dataset.accent).toBe("teal");
    expect(screen.getByRole("button", { name: "Teal" })).toHaveAttribute("aria-pressed", "true");
  });

  it("persists the chosen accent across remounts", async () => {
    const user = userEvent.setup();
    const { unmount } = render(<AccentPicker />);

    await user.click(screen.getByRole("button", { name: "Blue" }));

    expect(document.documentElement.dataset.accent).toBe("blue");
    expect(window.localStorage.getItem("accent")).toBe("blue");

    unmount();
    render(<AccentPicker />);

    expect(screen.getByRole("button", { name: "Blue" })).toHaveAttribute("aria-pressed", "true");
    expect(document.documentElement.dataset.accent).toBe("blue");
  });
});
