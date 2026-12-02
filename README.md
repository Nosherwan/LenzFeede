# LenzFeede

A personal, local-only desktop news reader. Enter a website address or browse the live
popular-feed ranking, the app finds each feed, and articles show up in a magazine-style layout. Built with Tauri v2, React, and TypeScript.

## Download

Latest release: <https://github.com/Nosherwan/LenzFeede/releases/latest>

| Platform | Download |
| --- | --- |
| macOS arm64 | [LenzFeede_0.1.3_aarch64.dmg](https://github.com/Nosherwan/LenzFeede/releases/download/v0.1.3/LenzFeede_0.1.3_aarch64.dmg) |
| Windows x64 | [LenzFeede_0.1.3_x64-setup.exe](https://github.com/Nosherwan/LenzFeede/releases/download/v0.1.3/LenzFeede_0.1.3_x64-setup.exe) |
| Linux x86_64 | [LenzFeede_0.1.3_amd64.deb](https://github.com/Nosherwan/LenzFeede/releases/download/v0.1.3/LenzFeede_0.1.3_amd64.deb) |

The builds are not notarized or signed with a paid developer certificate. The macOS app is ad-hoc signed so its bundle verifies correctly, but Gatekeeper may still require approval on first launch. Windows SmartScreen may warn.

### macOS first launch

Open the DMG, drag LenzFeede to Applications, and launch it. If macOS blocks the first launch, open **System Settings → Privacy & Security**, click **Open Anyway**, then confirm.

If macOS keeps asking, remove the download quarantine flag from the installed copy:

```sh
xattr -dr com.apple.quarantine /Applications/LenzFeede.app
```

These builds are ad-hoc signed but not notarized. Removing the quarantine flag only affects this app; it does not disable Gatekeeper system-wide.

## Prerequisites

- Rust (stable) and Node.js 20+
- macOS: Xcode Command Line Tools
- Linux: the Tauri v2 system dependencies for your distribution

## Develop

```sh
npm install
npm run tauri dev
```

## Other platforms

Native builds are produced by `.github/workflows/build.yml` on macOS, Ubuntu
22.04 and Windows runners. To build Linux locally with Docker (arm64 on Apple
Silicon):

```sh
docker build -f Dockerfile.linux -t lenzfeede-linux .
docker create --name lenzfeede-build lenzfeede-linux
docker cp lenzfeede-build:/app/src-tauri/target/release/bundle ./artifacts/linux
docker rm lenzfeede-build
```

Windows cross-compilation from macOS needs NSIS, LLVM, the MSVC Rust target and
`cargo-xwin`:

```sh
brew install nsis llvm
rustup target add x86_64-pc-windows-msvc
cargo install --locked cargo-xwin
SDKROOT= PATH="/opt/homebrew/opt/llvm/bin:$HOME/.cargo/bin:$PATH"   npm run tauri build -- --runner cargo-xwin   --target x86_64-pc-windows-msvc --bundles nsis
```

Cross-built Windows installers are unsigned and should be tested on Windows.
Linux bundles build in the Ubuntu container; arm64 packages run on arm64 Linux.
CI runs the build natively on each OS so x86_64 Linux and Windows artifacts do not
depend on macOS cross tooling. Pushing a `v*` tag publishes the macOS DMG,
Windows installer and Linux DEB to the GitHub release. Installers are unsigned.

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
available in the app from the sidebar’s **License** link. On first launch the
app is blocked by an acceptance gate until the user checks the agreement box;
the accepted version is stored locally.

The source repository is public for transparency and issue tracking. That does
not make the project open source: the EULA grants no rights to copy, modify, or
redistribute the source or binaries. Forking is a GitHub platform feature, not a
license grant.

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
- `src-tauri/target/release/bundle/dmg/LenzFeede_0.1.3_aarch64.dmg`

Frontend-only build: `npm run build`.
