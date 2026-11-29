import { useEffect, useMemo, useState } from "react";
import {
  addSource,
  getPopularFeeds,
  toAppError,
  type PopularFeed,
  type Source,
} from "../../lib/api";
import { openExternal } from "../../lib/open";
import SourceIcon from "../../components/SourceIcon";

const POPULAR_PAGE =
  "https://feeder.co/knowledge-base/rss-content/popular-rss-feeds/";

interface Props {
  sources: Source[];
  onClose: () => void;
  onAdded: (source: Source) => void;
}

type LoadState =
  | { status: "loading" }
  | { status: "ready"; feeds: PopularFeed[] }
  | { status: "error"; message: string };

function feedKey(url: string): string {
  return url.trim().replace(/\/+$/, "").toLowerCase();
}

export default function PopularFeedsPanel({ sources, onClose, onAdded }: Props) {
  const [state, setState] = useState<LoadState>({ status: "loading" });
  const [request, setRequest] = useState(0);
  const [query, setQuery] = useState("");
  const [adding, setAdding] = useState<string | null>(null);
  const [added, setAdded] = useState<Set<string>>(
    () => new Set(sources.map((source) => feedKey(source.feedUrl))),
  );
  const [rowErrors, setRowErrors] = useState<Record<string, string>>({});

  useEffect(() => {
    let active = true;
    setState({ status: "loading" });
    getPopularFeeds()
      .then((feeds) => {
        if (active) {
          setState({ status: "ready", feeds });
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setState({ status: "error", message: toAppError(error).message });
        }
      });
    return () => {
      active = false;
    };
  }, [request]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

  const existing = useMemo(
    () => new Set(sources.map((source) => feedKey(source.feedUrl))),
    [sources],
  );
  const visible = useMemo(() => {
    if (state.status !== "ready") {
      return [];
    }
    const needle = query.trim().toLowerCase();
    if (needle === "") {
      return state.feeds;
    }
    return state.feeds.filter(
      (feed) =>
        feed.title.toLowerCase().includes(needle) ||
        feed.host.toLowerCase().includes(needle) ||
        feed.feedUrl.toLowerCase().includes(needle),
    );
  }, [query, state]);

  const isAdded = (feed: PopularFeed) =>
    added.has(feedKey(feed.feedUrl)) || existing.has(feedKey(feed.feedUrl));

  const handleAdd = async (feed: PopularFeed) => {
    const key = feedKey(feed.feedUrl);
    if (isAdded(feed) || adding !== null) {
      return;
    }

    setAdding(key);
    setRowErrors((current) => {
      const next = { ...current };
      delete next[key];
      return next;
    });

    try {
      const source = await addSource(feed.feedUrl);
      setAdded((current) => new Set(current).add(key));
      onAdded(source);
    } catch (error: unknown) {
      const failure = toAppError(error);
      if (failure.kind === "duplicateSource") {
        setAdded((current) => new Set(current).add(key));
      } else {
        setRowErrors((current) => ({ ...current, [key]: failure.message }));
      }
    } finally {
      setAdding(null);
    }
  };

  const total = state.status === "ready" ? state.feeds.length : 0;

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        className="modal modal--popular"
        role="dialog"
        aria-modal="true"
        aria-labelledby="popular-feeds-title"
      >
        <header className="modal__header">
          <div>
            <p className="eyebrow">Discover</p>
            <h2 id="popular-feeds-title">Popular feeds</h2>
            <p className="modal__subtitle">
              Live top 100 from Feeder, ranked by what its readers follow.
            </p>
          </div>
          <div className="modal__header-actions">
            <button
              type="button"
              className="icon-button"
              onClick={() => setRequest((current) => current + 1)}
              disabled={state.status === "loading"}
              aria-label="Refresh popular feeds"
              title="Refresh"
            >
              ↻
            </button>
            <button type="button" className="icon-button" onClick={onClose} aria-label="Close">
              ×
            </button>
          </div>
        </header>

        <div className="popular__toolbar">
          <input
            type="search"
            className="popular__search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Filter by feed name or website"
            aria-label="Filter popular feeds"
            spellCheck={false}
          />
          <span className="popular__count" aria-live="polite">
            {state.status === "ready"
              ? `${visible.length} of ${total}`
              : state.status === "loading"
                ? "Loading…"
                : "Unavailable"}
          </span>
        </div>

        <div className="popular__list">
          {state.status === "loading" && (
            <div className="popular__status" aria-live="polite">
              <span className="spinner" aria-hidden="true" />
              <p>Fetching Feeder’s rankings…</p>
            </div>
          )}

          {state.status === "error" && (
            <div className="popular__status popular__status--error" role="alert">
              <p>{state.message}</p>
              <button
                type="button"
                className="button"
                onClick={() => setRequest((current) => current + 1)}
              >
                Try again
              </button>
            </div>
          )}

          {state.status === "ready" && visible.length === 0 && (
            <div className="popular__status">
              <p>No feeds match “{query.trim()}”.</p>
            </div>
          )}

          {state.status === "ready" &&
            visible.map((feed) => {
              const key = feedKey(feed.feedUrl);
              const rowError = rowErrors[key];
              const isAdding = adding === key;
              const alreadyAdded = isAdded(feed);

              return (
                <article
                  key={feed.feedUrl}
                  className={`popular-feed${alreadyAdded ? " is-added" : ""}`}
                >
                  <span className="popular-feed__rank">{feed.rank}</span>
                  <SourceIcon
                    source={{
                      title: feed.title,
                      siteUrl: feed.siteUrl,
                      feedUrl: feed.feedUrl,
                    }}
                    iconUrl={feed.iconUrl}
                    className="popular-feed__icon"
                  />
                  <div className="popular-feed__copy">
                    <h3 className="popular-feed__title">{feed.title}</h3>
                    <p className="popular-feed__host">{feed.host}</p>
                    {rowError !== undefined && (
                      <p className="popular-feed__error" role="alert">
                        {rowError}
                      </p>
                    )}
                  </div>
                  <button
                    type="button"
                    className={`button popular-feed__add${alreadyAdded ? " is-added" : ""}`}
                    onClick={() => void handleAdd(feed)}
                    disabled={alreadyAdded || isAdding || adding !== null}
                    title={feed.feedUrl}
                    aria-label={
                      alreadyAdded
                        ? `${feed.title} is already in your sources`
                        : `Add ${feed.title}`
                    }
                  >
                    {isAdding ? "Adding…" : alreadyAdded ? "Added" : "Add"}
                  </button>
                </article>
              );
            })}
        </div>

        <footer className="popular__footer">
          <span>Ranking by Feeder · updates daily</span>
          <button
            type="button"
            className="popular__source-link"
            onClick={() => void openExternal(POPULAR_PAGE)}
          >
            View source ↗
          </button>
        </footer>
      </div>
    </div>
  );
}
