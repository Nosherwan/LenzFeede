import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import AddSourcePanel from "./AddSourcePanel";
import { addSource, previewSource } from "../../lib/api";
import type { Preview, Source } from "../../lib/api";

vi.mock("../../lib/api", () => ({
  previewSource: vi.fn(),
  addSource: vi.fn(),
  toAppError: (error: unknown) => ({
    kind: "test",
    message: error instanceof Error ? error.message : String(error),
  }),
}));

const preview: Preview = {
  title: "Example Blog",
  feedUrl: "https://example.com/rss.xml",
  siteUrl: "https://example.com",
  provider: "direct",
  articles: [
    { title: "Newest post", imageUrl: "https://example.com/a.jpg", publishedAt: 1_000 },
    { title: "Second post", imageUrl: null, publishedAt: 900 },
    { title: "Third post", imageUrl: null, publishedAt: 800 },
  ],
};

const source: Source = {
  id: 7,
  title: "Example Blog",
  feedUrl: "https://example.com/rss.xml",
  siteUrl: null,
  addedAt: 0,
  provider: "direct",
  unreadCount: 3,
};

describe("AddSourcePanel", () => {
  beforeEach(() => {
    vi.mocked(previewSource).mockReset();
    vi.mocked(addSource).mockReset();
  });

  it("previews without saving, then saves only on Add", async () => {
    const user = userEvent.setup();
    const deferred = Promise.withResolvers<Preview>();
    vi.mocked(previewSource).mockReturnValue(deferred.promise);
    vi.mocked(addSource).mockResolvedValue(source);
    const onAdded = vi.fn();
    const onClose = vi.fn();

    render(<AddSourcePanel onClose={onClose} onAdded={onAdded} />);

    await user.type(screen.getByLabelText("Website address"), "example.com");
    await user.click(screen.getByRole("button", { name: "Preview" }));

    expect(screen.getByText("Looking for a feed…")).toBeInTheDocument();
    expect(previewSource).toHaveBeenCalledWith("example.com");

    deferred.resolve(preview);

    expect(await screen.findByText("Example Blog")).toBeInTheDocument();
    expect(screen.getByText("https://example.com/rss.xml")).toBeInTheDocument();
    expect(screen.getByText("Newest post")).toBeInTheDocument();
    expect(addSource).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() => expect(onAdded).toHaveBeenCalledWith(source));
    expect(addSource).toHaveBeenCalledWith("example.com");
    expect(onClose).toHaveBeenCalled();
  });

  it("flags a preview that comes through a search index", async () => {
    const user = userEvent.setup();
    vi.mocked(previewSource).mockResolvedValue({
      ...preview,
      title: "venturebeat.com",
      feedUrl: "https://news.google.com/rss/search?q=site%3Aventurebeat.com",
      siteUrl: "https://venturebeat.com",
      provider: "google",
    });

    render(<AddSourcePanel onClose={vi.fn()} onAdded={vi.fn()} />);

    await user.type(screen.getByLabelText("Website address"), "venturebeat.com");
    await user.click(screen.getByRole("button", { name: "Preview" }));

    expect(await screen.findByText("via Google News")).toBeInTheDocument();
    expect(screen.getByText(/Direct feed unavailable/)).toBeInTheDocument();
    expect(screen.getByText("https://news.google.com/rss/search?q=site%3Aventurebeat.com")).toBeInTheDocument();
  });

  it("shows the failure reason and retries the same address", async () => {
    const user = userEvent.setup();
    vi.mocked(previewSource)
      .mockRejectedValueOnce(new Error("No feed found at that address"))
      .mockResolvedValueOnce(preview);

    render(<AddSourcePanel onClose={vi.fn()} onAdded={vi.fn()} />);

    await user.type(screen.getByLabelText("Website address"), "https://broken.example");
    await user.click(screen.getByRole("button", { name: "Preview" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("No feed found at that address");
    expect(addSource).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Retry" }));

    expect(await screen.findByText("Newest post")).toBeInTheDocument();
    expect(previewSource).toHaveBeenCalledTimes(2);
    expect(previewSource).toHaveBeenLastCalledWith("https://broken.example");
  });
});
