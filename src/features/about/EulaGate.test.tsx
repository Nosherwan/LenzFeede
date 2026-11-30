import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import EulaGate from "./EulaGate";

describe("EulaGate", () => {
  it("requires explicit agreement and shows the full EULA", async () => {
    const user = userEvent.setup();
    const onAccept = vi.fn();

    render(<EulaGate onAccept={onAccept} onQuit={vi.fn()} />);

    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Before you use LenzFeede" })).toBeInTheDocument();
    expect(screen.getByText(/Review the agreement below/i)).toBeInTheDocument();
    expect(screen.getByText(/THE SOFTWARE IS PROVIDED "AS IS"/)).toBeInTheDocument();

    const agree = screen.getByRole("button", { name: "I agree and continue" });
    expect(agree).toBeDisabled();

    await user.click(screen.getByRole("checkbox"));
    expect(agree).toBeEnabled();
    await user.click(agree);
    expect(onAccept).toHaveBeenCalledTimes(1);
  });

  it("offers a quit action without accepting", async () => {
    const user = userEvent.setup();
    const onQuit = vi.fn();

    render(<EulaGate onAccept={vi.fn()} onQuit={onQuit} />);
    await user.click(screen.getByRole("button", { name: "Quit" }));

    expect(onQuit).toHaveBeenCalledTimes(1);
  });
});
