# Windows build and installation

## Current 2.0.1 distribution

Checkout `v2.0.1-pre-release` for the exact Windows release source. Main may contain documentation updates while retaining the published Linux 2.0.0 application source. Use the commands below from the Windows tag or `windows/2.0.1-pre-release`.

The 2.0.1 MSVC build produces `target/release/bundle/nsis/UrodLauncher-Setup-2.0.1.exe`, `target/release/bundle/msi/UrodLauncher-2.0.1-x64.msi` and `target/release/UrodLauncher.exe`. Distribution names the latter `UrodLauncher-2.0.1-Windows-x64.exe`. It was launched successfully with only the EXE copied outside the build tree. WebView2 remains required; Java is required for Minecraft. The optional ZIP carries the same EXE with GPL/provenance notices and usage instructions; it uses the standard shared app data directory.

NSIS upgrade from 2.0.0 completed with exit 0, version 2.0.1 and unchanged application database table digests. Start Menu launch and native About were verified. MSI ProductVersion is 2.0.1, template `x64;0`, ALLUSERS=1. MSI installation remains BLOCKED in the non-elevated session; use NSIS for the verified installation route. No signing certificate is configured.

Final distribution sizes and hashes are published in the release's `SHA256SUMS.txt`; the post-upload verification report records the exact build commit and download comparison. Do not compare these with the historical 2.0.0 hashes below. Linux 2.0.0 packages and pinned Nix artifact remain unchanged.

## Historical adaptation build (2.0.0)

Source: `v2.0.0-pre-release` (`5a0b4fd12eba5ca02762c2ce877771c29e079e8e`). Build target: Windows x86_64 MSVC. The repository pins Rust 1.95.0 and pnpm 10.30.3 in `package.json`.

## Prerequisites

Install Visual Studio 2022 C++ Build Tools, a Windows 10/11 SDK, Rust MSVC with rustfmt/Clippy, Node.js compatible with this workspace, pnpm 10.30.3 and WebView2 Runtime. Tauri downloads NSIS/WiX tooling as needed for its bundles. JDK 21 is useful for actual Minecraft 1.21.x launch tests.

## Commands

From the repository root in PowerShell:

```powershell
pnpm install --frozen-lockfile
pnpm prepr:frontend:app
pnpm build
cargo fmt --package urod-launcher --package urod-app-lib --package urod-launcher-core --check
cargo check --locked -p urod-launcher -p urod-app-lib -p urod-launcher-core --all-targets
cargo clippy --locked -p urod-launcher -p urod-app-lib -p urod-launcher-core --all-targets --no-deps -- -D warnings
cargo test --locked -p urod-launcher -p urod-app-lib -p urod-launcher-core
pnpm app:build --bundles nsis,msi
```

`scripts/build.mjs` renames Tauri bundles to `UrodLauncher-Setup-2.0.0.exe` and `UrodLauncher-2.0.0-x64.msi`. The native executable is `target/release/UrodLauncher.exe`. No Authenticode certificate or updater signing key is supplied; these artifacts are unsigned and the application updater remains disabled. The release tag remains Pre-Release.

## Local results

The final local build completed with these unsigned artifacts:

| Artifact                                                  |             Size | SHA-256                                                            |
| --------------------------------------------------------- | ---------------: | ------------------------------------------------------------------ |
| `target/release/bundle/nsis/UrodLauncher-Setup-2.0.0.exe` |  7,339,830 bytes | `6669E0F2BFA78A7B0709D195D8BA9B5BB93CCA2132328C4762AC0392DDDE08B6` |
| `target/release/bundle/msi/UrodLauncher-2.0.0-x64.msi`    |  9,859,072 bytes | `D5413501131DCCD5433BF6483E1EFB53E47E04AB6BE9B084F4094823EF800036` |
| `target/release/UrodLauncher.exe`                         | 24,125,440 bytes | `7419AF4227AB3953238B637EF140BAF06D4B689CE77B6DBDDDDE1FB7CEA00FA9` |

`target/release/bundle/SHA256SUMS-windows.txt` contains the same hashes. The local NSIS install succeeded and registered version 2.0.0. The MSI contains ProductVersion 2.0.0 and requests a per-machine installation. Its silent installation could not elevate in the current non-elevated session (Windows Installer error 1925); see [WINDOWS-QA-REPORT.md](WINDOWS-QA-REPORT.md). The CI Windows job builds both formats, smoke tests the NSIS installed window, verifies MSI metadata and uploads checksums.

The installed NSIS executable has SHA-256 `DBBDC831E3A367AF53FE1C6560625B4F13514AF950554373A07F204B615200CE`, which differs from the standalone EXE hash above. A byte comparison found exactly three differing bytes: Tauri patches its embedded bundle-type marker from `__TAURI_BUNDLE_TYPE_VAR_UNK` to `__TAURI_BUNDLE_TYPE_VAR_NSS` for NSIS. This is the expected package-specific executable; its size is the same 24,125,440 bytes. Tauri's `tauri-utils` 2.10.0 `platform.rs` documents this binary patch and maps `NSS` to `BundleType::Nsis`.
