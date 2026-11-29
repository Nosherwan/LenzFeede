import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import ShareMenu from "./ShareMenu";
import { openExternal } from "../../lib/open";
import type { Article } from "../../lib/api";

vi.mock("../../lib/open", () => ({
  openExternal: vi.fn().mockResolvedValue(undefined),
}));

const article: Article = {
  id: 1,
  sourceId: 1,
  sourceTitle: "Example Source",
  sourceProvider: "direct",
  title: "A story to share",
  link: "https://example.com/story?utm=1",
  summary: "",
  content: null,
  imageUrl: null,
  publishedAt: null,
  read: false,
  starred: false,
};

describe("ShareMenu", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it("opens platform share URLs with the encoded article link", async () => {
    const user = userEvent.setup();
    render(<ShareMenu article={article} onClose={vi.fn()} />);

    await user.click(screen.getByRole("menuitem", { name: "LinkedIn" }));

    expect(openExternal).toHaveBeenCalledWith(
      "https://www.linkedin.com/sharing/share-offsite/?url=https%3A%2F%2Fexample.com%2Fstory%3Futm%3D1",
    );
  });

  it("copies the link for Instagram, which has no share URL", async () => {
    const user = userEvent.setup();
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(window.navigator, "clipboard", {
      configurable: true,
      value: { writeText },
    });
    const onClose = vi.fn();
    render(<ShareMenu article={article} onClose={onClose} />);

    await user.click(screen.getByRole("menuitem", { name: "Instagram" }));

    await waitFor(() => expect(writeText).toHaveBeenCalledWith(article.link));
    await waitFor(() => expect(openExternal).toHaveBeenCalledWith("https://www.instagram.com/"));
    expect(onClose).toHaveBeenCalled();
  });

  it("uses the configured Mastodon instance", async () => {
    const user = userEvent.setup();
    window.localStorage.setItem("mastodonInstance", "hachyderm.io");
    render(<ShareMenu article={article} onClose={vi.fn()} />);

    await user.click(screen.getByRole("menuitem", { name: "Mastodon" }));

    expect(openExternal).toHaveBeenCalledWith(
      "https://hachyderm.io/share?text=A%20story%20to%20share%20https%3A%2F%2Fexample.com%2Fstory%3Futm%3D1",
    );
  });
});
