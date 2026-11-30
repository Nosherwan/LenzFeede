# LenzFeede: Requirements

A working baseline, not a frozen specification. Features that make the reader better and stay simple are allowed; keep the layering, offline behaviour, and test rules below intact, and document additions in "Implemented extensions".

## Goal

A personal, local-only desktop news reader built with **Tauri v2**. The user enters a website address, the app finds its feed, and shows articles in a magazine-style layout. Runs on macOS now; must stay portable to Linux later.

## Stack

- Tauri v2 (Rust backend), desktop only; macOS is the primary target, with Linux and Windows bundles built natively in CI
- Frontend: Vite + React + TypeScript, plain CSS (no UI framework, no CSS-in-JS)
- Rust crates: `reqwest` (with `rustls-tls`), `feed-rs`, `scraper`, `rusqlite` (bundled), `serde`, `tokio`, `quick-xml` (Bing News image data)
- Tauri plugins: `tauri-plugin-opener`
- Tests: Rust built-in test harness (+ `wiremock` or `httpmock` as a dev-dependency); Vitest + React Testing Library on the frontend
- No AI, no external APIs, no accounts, no telemetry

## Functional requirements

1. **Add source**: text input for a web address. Backend fetches it, then:
   - if the response is already RSS/Atom/JSON Feed, use it directly
   - otherwise parse HTML for `<link rel="alternate" type="application/rss+xml|application/atom+xml">`
   - otherwise try `/feed`, `/rss`, `/atom.xml`, `/feed.xml`, `/rss.xml`
   - if the address errors out or returns a non-2xx status, probe those five paths at the origin root in parallel with a 4 s per-request timeout, then continue to indirect search
   - if nothing is found, show a clear error
   - **Preview before saving**: after the address is entered, show a preview panel with a loading state, then either the result or an error. Success shows site title, discovered feed URL, and the 3 latest article titles (with images if available, including an `og:image` fallback), plus an "Add" button. Failure shows the reason (invalid URL, unreachable, timeout, HTTP status, no feed found) and a "Retry" button. Nothing is saved until the user confirms with "Add". Implement as a backend command `preview_source(url)` that does not touch the database.
2. **Manage sources**: sidebar lists sources with unread count and a favicon; drag rows to reorder them and drag the sidebar edge to resize it (both persisted); allow remove, rename, and mark all of a source's articles read. Selecting "All" shows a merged feed sorted by date (newest first).
3. **Fetch**: all fetching happens in Rust (avoids CORS). Refresh on launch and via a manual refresh button (top-level Sources action and Settings). Settings also offers an auto-refresh interval (Off / 15 / 30 / 60 minutes). Use a 15 s timeout, a custom User-Agent, and fetch sources concurrently. One failing source must not block others; show a plain-language per-source error in a dismissible banner with retry, and state that saved articles are unaffected.
4. **Storage**: SQLite file at `~/Library/Application Support/com.nosh.lenzfeede/lenzfeede.sqlite3` on macOS (bundle identifier `com.nosh.lenzfeede`). Tables: `sources`, `articles` (unique on source + guid/link). Keep read/unread and starred flags. Articles persist between launches. A one-time startup migration moves the old `com.nosh.newsaggregator` database and WebKit preferences into the new identifier.
5. **Magazine layout** (main view):
   - first article as a large hero card, remaining articles in a responsive CSS grid with mixed card sizes
   - each card: image, title, source name, relative time, short summary (plain text, HTML stripped)
   - image from `media:content`/enclosure, else Bing News `News:Image`, else first `<img>` in content, else the article page (Open Graph, Twitter card, JSON-LD, or first plausible inline image; lazy and persisted), else a neutral text-only card
   - layout must scale from about 900 px up to ultra-wide (3440 px): use `auto-fill`/`minmax` grid and a max content width of about 2200 px; no fixed pixel-only layouts
6. **Reading**: clicking a card opens a simple in-app reader panel (title, image, sanitized feed content, "Open original" button). Sanitize HTML before rendering (use `DOMPurify`). Mark the article read on open.
7. **Sharing**: each article offers a share menu with these actions: Copy link, Email, X, Facebook, LinkedIn, Reddit, WhatsApp, Mastodon (user-configurable instance, default `mastodon.social`). Implement as plain URL templates opened with `tauri-plugin-opener`. No SDKs, no OAuth.
8. **Theme**: light and dark themes, both fully designed (not just inverted). A toggle offers System / Light / Dark, defaults to System, and the choice persists. Implement with CSS variables on a `data-theme` attribute; no hard-coded colors outside the variable definitions. Ensure readable contrast in both themes.
9. **Animations**: subtle, CSS-only (no animation libraries), about 150-300 ms with ease-out easing. Use them for: card hover lift/shadow, card fade-in on load (light stagger), reader panel slide-in, share menu and preview panel fade/scale, loading skeletons or spinner, theme color transition. Animate only `transform` and `opacity` where possible, and respect `prefers-reduced-motion` by disabling them.
10. **Misc**: star/unstar, toggle an individual card read/unread, filter "Unread" / "Read" / "Starred", and a persisted "Hide read in All" setting. OPML import/export is **not** required.
11. **Data reset**: a danger-zone "Delete all app data" button opens a full warning dialog (role=alertdialog) listing exactly what is removed: every source and article, read/starred history, and local preferences. Confirming securely deletes database rows (`secure_delete`, sequence reset, `VACUUM`) and clears `localStorage`/`sessionStorage`, then reloads the app. Exported JSON backups are separate files and are not touched.
12. **Backup and restore**: Settings offers Export and Import through native save/open dialogs. Export writes pretty-printed, versioned JSON (`format: "lenzfeede-backup"`, `version: 1`) containing sources (title, feed URL, site URL, provider, position, added time) and articles (source feed URL, external id, title, link, summary, content, image URL, published time, read, starred). Import validates format/version and **merges**: existing source URLs and article external ids are kept unchanged; missing items are inserted in a transaction. A summary banner reports new versus already-present items. Appearance preferences are not part of the backup.
13. **About**: a sidebar footer action opens an in-app guide covering feed discovery, popular feeds, reading/organising, sharing, appearance, backup/privacy and keyboard shortcuts, with the LenzFeede icon and version.
14. **License**: a sidebar **License** action opens a license dialog showing the Freeware End User License Agreement and a plain-language summary: free personal install/use, no resale or redistribution, as is, no warranty, no guaranteed support or updates, and no liability to the maximum extent permitted by law. Warranty and liability sections are prominent all-caps text. On first launch a blocking gate displays the full agreement and requires an explicit checkbox plus "I agree and continue"; "Quit" exits the app. The accepted EULA version and timestamp are stored in localStorage, so the gate reappears after a version bump or data reset. The repository includes `LICENSE.txt`; package/Cargo metadata point to it.

## Implemented extensions

The baseline above is not frozen. These additions are part of the app and are tested and documented here.

- **Indirect feeds.** If direct discovery fails (no feed, blocked by bot protection, HTTP error, timeout), try Google News RSS (`site:<host>`) then Bing News RSS. Persist the provider (`direct`, `google`, `bing`) and show a link icon plus "via Google News"/"via Bing News" in the preview, sidebar, top bar, cards, and reader. Only the site host is sent to the index; direct feeds always win.
- **FeedBurner aliases.** A `feedproxy.google.com` URL that 404s is retried as `https://feeds.feedburner.com/<path>` before probing origin paths and falling back to search indexes.
- **Popular feeds.** Sidebar “Popular feeds” opens a live top-100 picker sourced from Feeder’s public ranking page. The backend parses the ranking table (rank, name, site host, feed URL, icon) on each open; the modal supports search, one-click add, duplicate detection, per-feed errors, retry, and a link to the source page. No ranking data is stored locally beyond the sources the user adds.
- **Origin probes on failure.** When the supplied page cannot be fetched or returns a non-2xx status, the five common feed paths are probed at the origin root concurrently (4 s timeout each), so a dead page or article URL does not skip well-known feeds. Runs before Google/Bing search.
- **Search-index images.** Read Bing News `<News:Image>` as an image fallback.
- **Preview images.** When the three preview entries carry no image, fetch `og:image` from their article pages concurrently (maximum three requests).
- **Persisted reader images.** A lazy `og:image` lookup is written to `articles.image_url` once, so later launches render the image without refetching the article page.
- **Accent palettes.** Eight accents (teal, blue, indigo, violet, rose, red, orange, green), each with light/dark tokens and a persisted choice.
- **Share affordances.** A visible Copy button per card; Instagram copies the link and opens Instagram because it has no web share intent.
- **Feed icons.** Each source shows its site favicon (`/favicon.ico` from the site origin), falls back to DuckDuckGo's icon service, then to its initial.
- **Per-source read state.** The source row offers "mark all as read", which updates the unread count and the merged view without opening each article.
- **Source ordering.** Sources can be dragged in the sidebar; the order is stored in SQLite (`sources.position`, migration v3) and survives restarts.
- **Per-card read toggle.** Every card has a read/unread button; it updates the article flag, the source unread count, and the current filter immediately.
- **Read views.** A Read filter lists read articles. "Hide read in All" (Settings, persisted) turns the All view into an unread inbox while read items remain reachable through the Read and Starred filters.
- **Resizable sidebar.** A 200–520 px drag handle with keyboard arrow support and double-click reset; the width is persisted alongside the other appearance preferences.
- **Article-page images.** When the feed has no image, the reader tries Open Graph, Twitter card, `image_src`, JSON-LD `image`, then the first plausible inline `<img>`; found URLs are persisted on the article.
- **Refresh controls.** Settings contains a manual "Refresh now" button and an auto-refresh interval selector (Off / 15 / 30 / 60 minutes, persisted).
- **Keyboard shortcuts.** `j`/`k` move the card focus, `o` or Enter opens it, `m` marks it read, `s` toggles starring; shortcuts pause while typing or while a dialog is open.

## Non-functional requirements

- Keep code small and readable. Structure is specified in "Structure and extensibility" below.
- Expose backend via Tauri `#[tauri::command]` functions; configure the minimum capabilities/permissions needed in `src-tauri/capabilities/`.
- No macOS-only APIs or crates; avoid platform-specific code so a Linux build only needs `cargo tauri build` on Linux.
- Offline: show stored articles when the network is unavailable.
- Startup under 2 seconds with up to about 5,000 stored articles.

## Structure and extensibility

Organize so future features (OPML, search, categories, new share targets) can be added without rewriting existing code. Keep layers separate and small.

```
src-tauri/src/
  main.rs / lib.rs     app setup, command registration only
  commands.rs          thin Tauri commands; no business logic
  models.rs            shared structs (Source, Article, Preview)
  error.rs             one AppError type, serializable to the frontend
  db/                  connection, migrations, repository functions
  feeds/               discover.rs, fetch.rs, parse.rs, popular.rs, preview.rs
  backup.rs            versioned JSON export/import; merge-safe transaction
  migrate.rs           one-time identifier/database/WebKit-preferences migration
src/
  lib/api.ts           the ONLY place that calls `invoke`; typed wrappers
  lib/shareTargets.ts  share targets as data: { id, label, urlTemplate }
  features/            sources/, articles/, reader/, share/, theme/, about/
  components/          small shared UI pieces
  styles/              variables.css (theme tokens), base.css, animations.css
```

Rules:
- Business logic lives in `feeds/` and `db/`, not in commands or components.
- HTTP goes through a small `HttpClient` trait so tests can substitute a fake.
- DB schema changes go through versioned migrations (`PRAGMA user_version`), never ad-hoc `CREATE TABLE` edits.
- Adding a share target must be a one-line data change in `shareTargets.ts`.
- Components receive data via props or small hooks; no component talks to Tauri directly.
- No platform-specific code outside a clearly named `platform` module (and none is expected for now).

## Testing

Tests are required and must run offline with no real network access.

- **Rust** (`cargo test`): unit tests for feed discovery (feed URL directly, `<link rel="alternate">`, common-path fallback, parallel origin probes after unreachable/HTTP failures, nothing found), RSS/Atom/JSON Feed parsing (using small fixture files in `src-tauri/tests/fixtures/`), image extraction fallbacks, HTML stripping, and `preview_source` success/failure cases. DB tests use in-memory SQLite and cover migrations, de-duplication on re-fetch, read/starred state, JSON backup round-trips (including merge and invalid files), and the rename migration (directory move, database copy/rename, preference-copy). Use the fake `HttpClient` (or `wiremock`/`httpmock`) for HTTP.
- **Frontend** (`npm test`, Vitest + React Testing Library): tests for the add-source preview flow (loading, success, error, nothing saved until "Add"), share URL generation, theme toggle persistence, and magazine grid rendering from sample data. Mock `lib/api.ts`.
- No end-to-end or visual tests.
- Add or update tests together with each feature; do not leave failing or skipped tests.
- Provide one command to run everything (`npm run test:all`, running both `cargo test` and `npm test`).

## Out of scope

AI features, summaries, recommendations, cloud sync, user accounts, notifications, full-text search, mobile builds, auto-updater, end-to-end tests.

## Working rules for the agent

- Work in phases and verify each before moving on:
  1. Scaffold Tauri v2 + React/TS app; confirm `npm run tauri dev` launches.
  2. Rust: DB schema, feed discovery, fetch/parse, commands. Confirm `cargo check`.
  3. Frontend: sources sidebar, magazine grid, reader panel.
  4. Sharing menu, read/starred state, theme, polish.
- Check current Tauri v2 docs for plugin and capability syntax rather than guessing; v1 APIs do not apply.
- After each phase run `cargo check`, `npm run build` and `npm run test:all`; fix errors before continuing. Write the tests for each phase in that phase.
- Follow the layout in "Structure and extensibility" from phase 1; do not put everything in one file.
- Add a short README with run and build commands. Do not create extra docs.

## Acceptance checklist

- [ ] Enter a site URL (e.g. a blog home page), a feed is discovered and articles appear
- [ ] Entering a URL shows a preview (success with latest titles, or a clear error) and nothing is saved until "Add" is clicked
- [ ] Light and dark themes both look correct; System/Light/Dark toggle persists
- [ ] Animations are subtle and are disabled under reduced-motion
- [ ] Multiple sources merge into one magazine view; one broken source shows a friendly, actionable error with retry without breaking the rest
- [ ] Layout looks good at 1280 px and at 3440 px wide
- [ ] Reader panel renders sanitized content; "Open original" opens the default browser
- [ ] All share actions open the correct pre-filled URL
- [ ] A blocked site preview is labelled "via Google News" or "via Bing News" and nothing is saved before Add
- [ ] Image-less feeds show og:image art in the preview and persist resolved images for later launches
- [ ] "Delete all app data" shows the full warning, removes every source/article and local preference, and stays empty after restart
- [ ] Each source shows a favicon (or initial fallback), can be marked fully read, and can be dragged to reorder persistently
- [ ] Each card can be toggled read/unread without opening the reader
- [ ] Read filter lists read articles, and Hide-read in All persists across restarts
- [ ] Popular feeds opens a live top-100 list, filters by name/site, and adds a feed without leaving the modal
- [ ] The sidebar can be resized, and the width survives a restart
- [ ] Export writes a JSON backup; Import restores it into an empty library and safely merges duplicates into a populated one
- [ ] About LenzFeede explains the main features and shortcuts
- [ ] License opens the Freeware EULA and no-warranty/liability summary
- [ ] First launch is blocked until the EULA is explicitly accepted; acceptance persists across restarts
- [ ] Data persists across restarts; app works offline with cached articles
- [ ] Renaming to `com.nosh.lenzfeede`/`lenzfeede.sqlite3` migrates existing data and preferences exactly once
- [ ] Code follows the specified structure; `invoke` is only called from `lib/api.ts`
- [ ] `npm run test:all` passes offline (Rust and frontend suites)
- [ ] `npm run tauri build` produces a macOS `.app`
- [ ] CI produces macOS, Linux and Windows installers from native runners
