import { useEffect } from "react";
import { openExternal } from "../../lib/open";

interface Props {
  onClose: () => void;
}

const SHORTCUTS: [string, string][] = [
  ["j / k", "Move between articles"],
  ["o / Enter", "Open the focused article"],
  ["m", "Mark the focused article read"],
  ["s", "Star or unstar the focused article"],
];

export default function AboutPanel({ onClose }: Props) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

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
      <div className="modal modal--about" role="dialog" aria-modal="true" aria-labelledby="about-title">
        <header className="about__header">
          <img className="about__icon" src="/lenzfeede.png" alt="" width={52} height={52} />
          <div>
            <h2 id="about-title">LenzFeede</h2>
            <p className="about__meta">Version 0.1.0 · a local-only feed reader</p>
          </div>
          <button type="button" className="icon-button" onClick={onClose} aria-label="Close">
            ×
          </button>
        </header>

        <div className="about__body">
          <p className="about__lead">
            LenzFeede gathers the sites you follow into one quiet, magazine-style reading
            view. Everything stays on this Mac: no account, no sync, no telemetry.
          </p>

          <section className="about__section">
            <h3>Add feeds</h3>
            <p>
              Paste a website or feed address. LenzFeede finds the RSS/Atom feed from the
              page, common feed paths, or a Google/Bing index when a site blocks direct
              requests. The preview shows the latest stories before anything is saved.
            </p>
          </section>

          <section className="about__section">
            <h3>Discover</h3>
            <p>
              <strong>Popular feeds</strong> fetches Feeder’s live top-100 ranking. Search
              it, inspect the site and icon, and add a feed in one click.
            </p>
          </section>

          <section className="about__section">
            <h3>Read and organise</h3>
            <p>
              The newest story becomes the hero card; the rest form a responsive magazine
              grid. Open a card for the distraction-free reader, star stories, and switch
              between All, Unread, Read, and Starred. Mark individual cards, whole sources,
              or everything read. Rename or remove sources, drag them to reorder, and drag
              the sidebar edge to resize it.
            </p>
          </section>

          <section className="about__section">
            <h3>Share</h3>
            <p>
              Every card has a share menu: copy the link, email it, post it to X, Facebook,
              LinkedIn or Mastodon, or open Instagram with the link copied. Links open in
              your default browser.
            </p>
          </section>

          <section className="about__section">
            <h3>Make it yours</h3>
            <p>
              Follow the system theme or choose light or dark, then pick one of eight
              accents. Hide read stories in All, choose an auto-refresh interval, and the
              choices persist between launches.
            </p>
          </section>

          <section className="about__section">
            <h3>Your data</h3>
            <p>
              Sources, articles, and read/starred state live in a local SQLite database.
              Export writes a versioned JSON backup; Import adds missing sources and
              articles without overwriting what is already here. A broken feed never
              deletes its saved articles. Settings also has a Danger zone that deletes every source, article and local preference after a full warning; export a backup first if you want a copy.
            </p>
          </section>

          <section className="about__section">
            <h3>Keyboard</h3>
            <dl className="about__shortcuts">
              {SHORTCUTS.map(([key, description]) => (
                <div key={key}>
                  <dt>
                    <kbd>{key}</kbd>
                  </dt>
                  <dd>{description}</dd>
                </div>
              ))}
            </dl>
          </section>

          <p className="about__credit">
            Popular-feed ranking by{" "}
            <button
              type="button"
              className="about__link"
              onClick={() =>
                void openExternal(
                  "https://feeder.co/knowledge-base/rss-content/popular-rss-feeds/",
                )
              }
            >
              Feeder
            </button>
            . Released as freeware under the LenzFeede End User License Agreement. Built for personal, local reading.
          </p>
        </div>

        <footer className="about__footer">
          <button type="button" className="button button--primary" onClick={onClose}>
            Close
          </button>
        </footer>
      </div>
    </div>
  );
}
