import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import MagazineGrid from "./MagazineGrid";
import type { Article } from "../../lib/api";

function article(id: number, overrides: Partial<Article> = {}): Article {
  return {
    id,
    sourceId: 1,
    sourceTitle: "Example Source",
    sourceProvider: "direct",
    title: `Story ${id}`,
    link: `https://example.com/${id}`,
    summary: "A short summary.",
    content: null,
    imageUrl: null,
    publishedAt: 1_700_000_000_000,
    read: false,
    starred: false,
    ...overrides,
  };
}

describe("MagazineGrid", () => {
  it("renders a hero card plus the remaining cards", () => {
    const articles = [
      article(1, { title: "Hero story", imageUrl: "https://example.com/hero.jpg" }),
      article(2, { title: "Second story" }),
      article(3, { title: "Third story" }),
      article(4, { title: "Fourth story" }),
    ];

    render(
      <MagazineGrid
        articles={articles}
        loading={false}
        onOpen={vi.fn()}
        onToggleStar={vi.fn()}
        onToggleRead={vi.fn()}
      />,
    );

    expect(screen.getAllByRole("article")).toHaveLength(4);
    expect(screen.getByRole("heading", { level: 2, name: "Hero story" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 3, name: "Second story" })).toBeInTheDocument();
    expect(screen.getAllByText("Example Source")).toHaveLength(4);
    expect(screen.getAllByText("A short summary.")).toHaveLength(4);
  });

  it("shows skeletons during the first load", () => {
    render(
      <MagazineGrid articles={[]} loading onOpen={vi.fn()} onToggleStar={vi.fn()} onToggleRead={vi.fn()} />,
    );

    expect(screen.getByLabelText("Loading articles")).toBeInTheDocument();
  });

  it("shows an empty state when the filter has no articles", () => {
    render(
      <MagazineGrid
        articles={[]}
        loading={false}
        onOpen={vi.fn()}
        onToggleStar={vi.fn()}
        onToggleRead={vi.fn()}
      />,
    );

    expect(screen.getByText("Nothing here yet")).toBeInTheDocument();
  });

  it("toggles read state from a card button", async () => {
    const user = userEvent.setup();
    const onToggleRead = vi.fn();

    render(
      <MagazineGrid
        articles={[article(1, { title: "Read me" })]}
        loading={false}
        onOpen={vi.fn()}
        onToggleStar={vi.fn()}
        onToggleRead={onToggleRead}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Mark as read" }));
    expect(onToggleRead).toHaveBeenCalledWith(expect.objectContaining({ id: 1 }));
  });
});
