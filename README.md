# News Aggregator

A personal, local-only desktop news reader. Enter a website address, the app finds its feed,
and articles show up in a magazine-style layout. Built with Tauri v2, React, and TypeScript.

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

The macOS app bundle is written to `src-tauri/target/release/bundle/macos/`.
