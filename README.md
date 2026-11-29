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

On this Mac, the linker needs the Command Line Tools 26.5 SDK, so build with:

```sh
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk \
PATH="$HOME/.cargo/bin:$PATH" \
npm run tauri build
```

The `SDKROOT` override works around the installed linker not reading the default
SDK 27 `.tbd` stubs; the `PATH` prefix makes sure rustup's Cargo is used. On a
machine without those issues, plain `npm run tauri build` is enough.

Outputs:

- `src-tauri/target/release/bundle/macos/News Aggregator.app`
- `src-tauri/target/release/bundle/dmg/News Aggregator_0.1.0_aarch64.dmg`

Frontend-only build: `npm run build`.
