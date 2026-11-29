# News Aggregator: Requirements

Instructions for an LLM coding agent. Build exactly what is listed. Do not add features, abstractions, or dependencies beyond this file.

## Goal

A personal, local-only desktop news reader built with **Tauri v2**. The user enters a website address, the app finds its feed, and shows articles in a magazine-style layout. Runs on macOS now; must stay portable to Linux later.

## Stack (fixed)

- Tauri v2 (Rust backend), no mobile targets
- Frontend: Vite + React + TypeScript, plain CSS (no UI framework, no CSS-in-JS)
- Rust crates: `reqwest` (with `rustls-tls`), `feed-rs`, `scraper`, `rusqlite` (bundled), `serde`, `tokio`
- Tauri plugins: `tauri-plugin-opener`
- Tests: Rust built-in test harness (+ `wiremock` or `httpmock` as a dev-dependency); Vitest + React Testing Library on the frontend
- No AI, no external APIs, no accounts, no telemetry

## Functional requirements

1. **Add source**: text input for a web address. Backend fetches it, then:
   - if the response is already RSS/Atom/JSON Feed, use it directly
   - otherwise parse HTML for `<link rel="alternate" type="application/rss+xml|application/atom+xml">`
   - otherwise try `/feed`, `/rss`, `/atom.xml`, `/feed.xml`, `/rss.xml`
   - if nothing is found, show a clear error
   - **Preview before saving**: after the address is entered, show a preview panel with a loading state, then either the result or an error. Success shows site title, discovered feed URL, and the 3 latest article titles (with images if available), plus an "Add" button. Failure shows the reason (invalid URL, unreachable, timeout, HTTP status, no feed found) and a "Retry" button. Nothing is saved until the user confirms with "Add". Implement as a backend command `preview_source(url)` that does not touch the database.
2. **Manage sources**: sidebar lists sources with unread count; allow remove and rename. Selecting "All" shows a merged feed sorted by date (newest first).
3. **Fetch**: all fetching happens in Rust (avoids CORS). Refresh on launch and via a manual refresh button. Use a 15 s timeout, a custom User-Agent, and fetch sources concurrently. One failing source must not block others.
4. **Storage**: SQLite file in the Tauri app data dir. Tables: `sources`, `articles` (unique on source + guid/link). Keep read/unread and starred flags. Articles persist between launches.
5. **Magazine layout** (main view):
   - first article as a large hero card, remaining articles in a responsive CSS grid with mixed card sizes
   - each card: image, title, source name, relative time, short summary (plain text, HTML stripped)
   - image from `media:content`/enclosure, else first `<img>` in content, else `og:image` of the article page (lazy, optional), else a neutral text-only card
   - layout must scale from about 900 px up to ultra-wide (3440 px): use `auto-fill`/`minmax` grid and a max content width of about 2200 px; no fixed pixel-only layouts
6. **Reading**: clicking a card opens a simple in-app reader panel (title, image, sanitized feed content, "Open original" button). Sanitize HTML before rendering (use `DOMPurify`). Mark the article read on open.
7. **Sharing**: each article offers a share menu with these actions: Copy link, Email, X, Facebook, LinkedIn, Reddit, WhatsApp, Mastodon (user-configurable instance, default `mastodon.social`). Implement as plain URL templates opened with `tauri-plugin-opener`. No SDKs, no OAuth.
8. **Theme**: light and dark themes, both fully designed (not just inverted). A toggle offers System / Light / Dark, defaults to System, and the choice persists. Implement with CSS variables on a `data-theme` attribute; no hard-coded colors outside the variable definitions. Ensure readable contrast in both themes.
9. **Animations**: subtle, CSS-only (no animation libraries), about 150-300 ms with ease-out easing. Use them for: card hover lift/shadow, card fade-in on load (light stagger), reader panel slide-in, share menu and preview panel fade/scale, loading skeletons or spinner, theme color transition. Animate only `transform` and `opacity` where possible, and respect `prefers-reduced-motion` by disabling them.
10. **Misc**: star/unstar, filter "Unread" / "Starred". OPML import/export is **not** required.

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
  feeds/               discover.rs, fetch.rs, parse.rs, preview.rs
src/
  lib/api.ts           the ONLY place that calls `invoke`; typed wrappers
  lib/shareTargets.ts  share targets as data: { id, label, urlTemplate }
  features/            sources/, articles/, reader/, share/, theme/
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

- **Rust** (`cargo test`): unit tests for feed discovery (feed URL directly, `<link rel="alternate">`, common-path fallback, nothing found), RSS/Atom/JSON Feed parsing (using small fixture files in `src-tauri/tests/fixtures/`), image extraction fallbacks, HTML stripping, and `preview_source` success/failure cases. DB tests use in-memory SQLite and cover migrations, de-duplication on re-fetch, and read/starred state. Use the fake `HttpClient` (or `wiremock`/`httpmock`) for HTTP.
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
- [ ] Multiple sources merge into one magazine view; one broken source shows an error without breaking the rest
- [ ] Layout looks good at 1280 px and at 3440 px wide
- [ ] Reader panel renders sanitized content; "Open original" opens the default browser
- [ ] All share actions open the correct pre-filled URL
- [ ] Data persists across restarts; app works offline with cached articles
- [ ] Code follows the specified structure; `invoke` is only called from `lib/api.ts`
- [ ] `npm run test:all` passes offline (Rust and frontend suites)
- [ ] `npm run tauri build` produces a macOS `.app`
