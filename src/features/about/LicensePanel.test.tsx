import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import LicensePanel from "./LicensePanel";

describe("LicensePanel", () => {
  it("shows the MIT warranty and liability disclaimer", () => {
    render(<LicensePanel onClose={vi.fn()} />);

    expect(screen.getByRole("heading", { name: "Freeware EULA" })).toBeInTheDocument();
    expect(screen.getByText(/free to install and use/i)).toBeInTheDocument();
expect(screen.getByText(/Resale or redistribution is not permitted/i)).toBeInTheDocument();
    expect(screen.getByText(/no liability for bugs, data loss/i)).toBeInTheDocument();
    expect(screen.getByText(/THE SOFTWARE IS PROVIDED "AS IS"/)).toBeInTheDocument();
    expect(screen.getByText(/Copyright \(c\) 2026 nosh/)).toBeInTheDocument();
  });

  it("closes by Escape, backdrop and button", async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    const { container } = render(<LicensePanel onClose={onClose} />);

    await user.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalledTimes(1);

    const closeButtons = screen.getAllByRole("button", { name: "Close" });
    await user.click(closeButtons[closeButtons.length - 1]);
    expect(onClose).toHaveBeenCalledTimes(2);

    await user.click(container.querySelector(".modal-backdrop")!);
    expect(onClose).toHaveBeenCalledTimes(3);
  });
});
