# LenzFeede

A personal, local-only desktop news reader. Enter a website address or browse the live
popular-feed ranking, the app finds each feed, and articles show up in a magazine-style layout. Built with Tauri v2, React, and TypeScript.

## Prerequisites

- Rust (stable) and Node.js 20+
- macOS: Xcode Command Line Tools
- Linux: the Tauri v2 system dependencies for your distribution

## Develop

```sh
npm install
npm run tauri dev
```

## Data

The local database lives at:

```text
~/Library/Application Support/com.nosh.lenzfeede/lenzfeede.sqlite3
```

On first launch after this rename, the old `com.nosh.newsaggregator` database
and WebKit preferences are migrated once. A copied/installed older build keeps
working; newer builds use the new identifier only.

## Backups

Settings → **Backup** → **Export** writes a versioned JSON file containing every
source, article, and read/starred flag. **Import** adds missing sources and
articles from a backup; existing items are left untouched. The in-app **About
LenzFeede** panel documents the reader, backup, and keyboard features.

## License

LenzFeede binaries are freeware under the [LenzFeede End User License
Agreement](LICENSE.txt): personal install/use only, no resale or redistribution,
provided as is with no warranty, support, or update guarantee. The same text is
available in the app from the sidebar’s **License** link.

## Test

```sh
npm run test:all   # cargo test + vitest, no network access required
```

## Build

```sh
npm run tauri build
```

`.cargo/config.toml` pins `SDKROOT` to Command Line Tools 26.5 because the
installed linker cannot read the default SDK 27 `.tbd` stubs. This applies to
`npm run tauri dev`, `cargo test`, and plain Cargo commands as well.

If the SDK moves or the project is copied to another machine, override it:

```sh
SDKROOT=/path/to/MacOSX.sdk npm run tauri build
```

Outputs:

- `src-tauri/target/release/bundle/macos/LenzFeede.app`
- `src-tauri/target/release/bundle/dmg/LenzFeede_0.1.0_aarch64.dmg`

Frontend-only build: `npm run build`.
