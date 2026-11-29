# News Aggregator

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

- `src-tauri/target/release/bundle/macos/News Aggregator.app`
- `src-tauri/target/release/bundle/dmg/News Aggregator_0.1.0_aarch64.dmg`

Frontend-only build: `npm run build`.
