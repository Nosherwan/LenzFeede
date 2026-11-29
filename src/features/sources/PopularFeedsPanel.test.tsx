import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import PopularFeedsPanel from "./PopularFeedsPanel";
import { addSource, getPopularFeeds } from "../../lib/api";
import type { PopularFeed, Source } from "../../lib/api";

vi.mock("../../lib/api", () => ({
  getPopularFeeds: vi.fn(),
  addSource: vi.fn(),
  toAppError: (error: unknown) => {
    const candidate = error as { kind?: string; message?: string };
    return {
      kind: candidate?.kind ?? "unknown",
      message: candidate?.message ?? String(error),
    };
  },
}));

vi.mock("../../lib/open", () => ({ openExternal: vi.fn() }));

const feeds: PopularFeed[] = [
  {
    rank: 1,
    title: "TechCrunch",
    host: "techcrunch.com",
    feedUrl: "https://techcrunch.com/feed/",
    siteUrl: "https://techcrunch.com",
    iconUrl: "https://icons.feeder.co/techcrunch.com",
  },
  {
    rank: 2,
    title: "BBC News",
    host: "bbc.co.uk",
    feedUrl: "https://feeds.bbci.co.uk/news/rss.xml",
    siteUrl: "https://bbc.co.uk",
    iconUrl: "https://icons.feeder.co/bbc.co.uk",
  },
];

const addedSource: Source = {
  id: 12,
  title: "TechCrunch",
  feedUrl: "https://techcrunch.com/feed/",
  siteUrl: "https://techcrunch.com",
  addedAt: 0,
  provider: "direct",
  unreadCount: 0,
};

describe("PopularFeedsPanel", () => {
  beforeEach(() => {
    vi.mocked(getPopularFeeds).mockReset();
    vi.mocked(addSource).mockReset();
  });

  it("loads the live list, filters it, and adds a feed", async () => {
    const user = userEvent.setup();
    const pending = Promise.withResolvers<PopularFeed[]>();
    vi.mocked(getPopularFeeds).mockReturnValue(pending.promise);
    vi.mocked(addSource).mockResolvedValue(addedSource);
    const onAdded = vi.fn();

    render(
      <PopularFeedsPanel
        sources={[
          {
            id: 3,
            title: "BBC",
            feedUrl: "https://feeds.bbci.co.uk/news/rss.xml",
            siteUrl: "https://bbc.co.uk",
            addedAt: 0,
            provider: "direct",
            unreadCount: 1,
          },
        ]}
        onClose={vi.fn()}
        onAdded={onAdded}
      />,
    );

    expect(screen.getByText("Fetching Feeder’s rankings…")).toBeInTheDocument();
    pending.resolve(feeds);

    expect(await screen.findByText("TechCrunch")).toBeInTheDocument();
    expect(screen.getByText("BBC News")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /BBC News is already/ })).toBeDisabled();

    await user.type(screen.getByLabelText("Filter popular feeds"), "tech");
    expect(screen.getByText("TechCrunch")).toBeInTheDocument();
    expect(screen.queryByText("BBC News")).not.toBeInTheDocument();
    expect(screen.getByText("1 of 2")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Add TechCrunch" }));

    await waitFor(() => expect(onAdded).toHaveBeenCalledWith(addedSource));
    expect(addSource).toHaveBeenCalledWith("https://techcrunch.com/feed/");
    expect(screen.getByRole("button", { name: /TechCrunch is already/ })).toBeDisabled();
  });

  it("keeps a failed add visible for retry", async () => {
    const user = userEvent.setup();
    vi.mocked(getPopularFeeds).mockResolvedValue(feeds);
    vi.mocked(addSource).mockRejectedValue({
      kind: "http",
      message: "The site refused the request (HTTP 403).",
    });

    render(<PopularFeedsPanel sources={[]} onClose={vi.fn()} onAdded={vi.fn()} />);

    await user.click(await screen.findByRole("button", { name: "Add TechCrunch" }));

    expect(
      await screen.findByText("The site refused the request (HTTP 403)."),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Add TechCrunch" })).toBeEnabled();
  });

  it("retries when the Feeder page cannot be loaded", async () => {
    const user = userEvent.setup();
    vi.mocked(getPopularFeeds)
      .mockRejectedValueOnce({ kind: "http", message: "Feeder is unavailable." })
      .mockResolvedValueOnce(feeds);

    render(<PopularFeedsPanel sources={[]} onClose={vi.fn()} onAdded={vi.fn()} />);

    expect(await screen.findByRole("alert")).toHaveTextContent("Feeder is unavailable.");
    await user.click(screen.getByRole("button", { name: "Try again" }));

    expect(await screen.findByText("TechCrunch")).toBeInTheDocument();
    expect(getPopularFeeds).toHaveBeenCalledTimes(2);
  });

  it("closes on Escape", async () => {
    const user = userEvent.setup();
    vi.mocked(getPopularFeeds).mockResolvedValue(feeds);
    const onClose = vi.fn();

    render(<PopularFeedsPanel sources={[]} onClose={onClose} onAdded={vi.fn()} />);

    await user.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalled();
  });
});
