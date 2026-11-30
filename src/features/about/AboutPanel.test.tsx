import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import AboutPanel from "./AboutPanel";
import { openExternal } from "../../lib/open";

vi.mock("../../lib/open", () => ({ openExternal: vi.fn() }));

describe("AboutPanel", () => {
  it("explains the main features and shortcuts", () => {
    render(<AboutPanel onClose={vi.fn()} />);

    expect(screen.getByRole("heading", { name: "LenzFeede" })).toBeInTheDocument();
    expect(screen.getByText(/local-only feed reader/)).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Add feeds" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Discover" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Read and organise" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Your data" })).toBeInTheDocument();
    expect(screen.getByText("j / k")).toBeInTheDocument();
    expect(screen.getByText("Move between articles")).toBeInTheDocument();
  });

  it("closes on Escape and links to the ranking source", async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    vi.mocked(openExternal).mockResolvedValue(undefined);

    render(<AboutPanel onClose={onClose} />);
    await user.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Feeder" }));
    expect(openExternal).toHaveBeenCalledWith(
      "https://feeder.co/knowledge-base/rss-content/popular-rss-feeds/",
    );
  });
});
