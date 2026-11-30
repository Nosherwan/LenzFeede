import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import DeleteDataPanel from "./DeleteDataPanel";

describe("DeleteDataPanel", () => {
  it("warns that all data and settings will be lost", async () => {
    const user = userEvent.setup();
    const onCancel = vi.fn();
    const onConfirm = vi.fn();

    render(<DeleteDataPanel onCancel={onCancel} onConfirm={onConfirm} />);

    expect(screen.getByRole("alertdialog")).toBeInTheDocument();
    expect(screen.getByText(/cannot be undone/i)).toBeInTheDocument();
    expect(screen.getByText(/Exported JSON backup files are separate files/i)).toBeInTheDocument();
    expect(screen.getByText(/Every source and downloaded article/i)).toBeInTheDocument();
    expect(screen.getByText(/read, unread and starred history/i)).toBeInTheDocument();
    expect(onConfirm).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onCancel).toHaveBeenCalled();
  });

  it("confirms deletion and surfaces a failure", async () => {
    const user = userEvent.setup();
    const pending = Promise.withResolvers<void>();
    const onConfirm = vi.fn().mockReturnValue(pending.promise);

    const { rerender } = render(<DeleteDataPanel onCancel={vi.fn()} onConfirm={onConfirm} />);

    await user.click(screen.getByRole("button", { name: "Delete everything" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("button", { name: "Deleting…" })).toBeDisabled();

    pending.reject(new Error("The database is busy."));
    await waitFor(() =>
      expect(screen.getByRole("alert")).toHaveTextContent("The database is busy."),
    );

    rerender(<DeleteDataPanel onCancel={vi.fn()} onConfirm={onConfirm} />);
    expect(screen.getByRole("button", { name: "Delete everything" })).toBeEnabled();
  });
});
