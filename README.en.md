<p align="center"><img src=".github/readme/banner-en.png" alt="UrodLauncher — Minecraft launcher for Gorod Urodov" width="1200"></p>

<p align="center"><strong>Your packs, content and skins in one launcher for Gorod Urodov and your own worlds.</strong></p>

<p align="center"><a href="README.md">Русский</a> · <a href="docs/FIGMA_IMPLEMENTATION_MAP.md">Figma implementation</a> · <a href="docs/TEST-REPORT.md">Test results</a></p>

UrodLauncher **2.0.0 Pre-Release** is the current development version in `main`. [Verification and limitations](docs/backend/PRE-RELEASE-2.md). The unchanged 1.0.0 Stable source is preserved in [release-1.0.0](https://github.com/Yozekkk/urod-launcher/tree/release-1.0.0).

## Download

**[UrodLauncher 2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) is published.** [Windows EXE](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-Setup-2.0.0.exe) · [DEB](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb) · [Fedora RPM](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm) · [Arch PKG](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.pkg.tar.zst) · [NixOS](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz) · [AppImage](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.AppImage) · [SHA-256](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/SHA256SUMS.txt).

 The unchanged graphical buttons below explicitly download **1.0.0 Stable**; their images retain the original version label.

<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/UrodLauncher-Setup-1.0.0.exe"><img src=".github/readme/download-windows.png" alt="Windows EXE" width="290"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/UrodLauncher-1.0.0-amd64.deb"><img src=".github/readme/download-debian.png" alt="Debian, Ubuntu and Linux Mint DEB" width="290"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/UrodLauncher-1.0.0-x86_64.pkg.tar.zst"><img src=".github/readme/download-arch.png" alt="Arch, EndeavourOS and Manjaro PKG" width="290"></a>
</p>

The buttons download installers from the [official v1.0.0 release](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0). Compare each file with [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/SHA256SUMS.txt). Windows packages are not Authenticode signed; in-app automatic updates remain disabled.

## Library opens first

Every launch opens the Library. Create a pack, choose Vanilla, Fabric, Forge, NeoForge or Quilt, install Minecraft, start and stop the game, and find, sort, import or export your packs.

<p align="center"><img src="docs/screenshots/readme/library.png" alt="Real UrodLauncher Library window with two isolated test packs" width="1000"></p>

<sub>Historical screenshots from the previous interface version are retained unchanged. Captured from the running Tauri app at 1280×720 with isolated test data. Blank cover slots belong to packs without custom icons.</sub>

## Features

| Catalog | Accounts |
| --- | --- |
| <img src="docs/screenshots/readme/catalog.png" alt="Live Modrinth catalog in UrodLauncher" width="520"> | <img src="docs/screenshots/readme/accounts.png" alt="Microsoft, Ely.by and a test Offline account" width="520"> |
| Browse Modrinth mods, shaders, resource packs and modpacks. Compatibility filters use the Minecraft version and loader. | Microsoft, Ely.by and Offline profiles can be stored and switched. Live sign-in is not claimed as tested without authorized credentials. |

A selected pack has installed-content controls, a game log, Java and memory settings. The engine verifies download hashes and supports cancellation and recovery where implemented.


Each account has local playtime statistics: observed game-process duration, launch count, last session and per-pack totals. Downloads and launcher idle time are excluded; persistence uses idempotent checkpoints and never invents historical playtime.

The Gallery combines real game screenshots from all packs, with thumbnails, full-size view, file/folder opening and newest/oldest sorting. The separate Modrinth catalog remains available; installed content is managed within its target pack, respecting its game version, loader and dependencies.

The news panel displays actual YrodNews Telegram posts, newest first, with images, dates, expandable text, direct links and forced refresh. A five-minute cache retains the last feed offline; Telegram HTML changes may require parser updates.

## Skins

<p align="center"><img src="docs/screenshots/readme/skins.png" alt="Real UrodLauncher skin library and 3D preview" width="1000"></p>

Import a 64×64 or 64×32 PNG up to 1 MB, choose Classic/Steve or Slim/Alex, rotate the 3D model, rename a skin or replace its texture. Per-account application history persists on disk.

<details>
<summary>View skin history</summary>
<p align="center"><img src="docs/screenshots/figma-rc/skin-history-860.png" alt="A test account's skin history after restarts" width="700"></p>
</details>

Skin management now lives inside the selected account in Accounts. Only Microsoft accounts with a backend-verified Minecraft entitlement may manage skins. Offline and Ely.by profiles have no skin-management access. The existing library and 3D preview are retained; real licensed-account upload and Microsoft/Ely.by sign-in remain unverified without an authorized account.

## Settings and customization

| Figma-based settings | Additional customization |
| --- | --- |
| <img src="docs/screenshots/readme/settings.png" alt="UrodLauncher global settings based on Figma" width="520"> | <img src="docs/screenshots/readme/customization.png" alt="Customization editor in the running UrodLauncher app" width="520"> |

Java is downloaded automatically for the required Minecraft version, verified, unpacked and probed before use; manual selection remains available. NixOS uses its local Nix runtime provider and compatibility wrapper where necessary. Global settings cover Java detection, memory and window dimensions, resource management and concurrent downloads. Packs can override Java and window dimensions. The additional editor exposes 37 customization controls; three old Home-only values remain readable for compatibility with saved data. Values survive application restarts. Unsupported synchronization, launch commands and other controls are visibly disabled.

## Installation

Download the published 2.0.0 files below and verify SHA256SUMS.txt. The retained graphical buttons labelled 1.0.0 above remain archival downloads.

| Platform | File / format | Install |
| --- | --- | --- |
| Windows 10/11 x64 | [`UrodLauncher-Setup-2.0.0.exe`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-Setup-2.0.0.exe) | Run the NSIS installer; unsigned Authenticode. |
| Debian / Ubuntu / Linux Mint x64 | [`UrodLauncher-2.0.0-amd64.deb`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb) | `sudo apt install ./UrodLauncher-2.0.0-amd64.deb` |
| Fedora x64 | [`UrodLauncher-2.0.0-x86_64.rpm`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm) | `sudo dnf install ./UrodLauncher-2.0.0-x86_64.rpm` |
| Arch / EndeavourOS / Manjaro x64 | [`UrodLauncher-2.0.0-x86_64.pkg.tar.zst`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.pkg.tar.zst) | `sudo pacman -U ./UrodLauncher-2.0.0-x86_64.pkg.tar.zst` |
| NixOS x64 | [Nix / flake](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz) | `nix --extra-experimental-features "nix-command flakes" profile install github:Yozekkk/urod-launcher/main` |
| Compatible Linux x64 | [`UrodLauncher-2.0.0-x86_64.AppImage`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.AppImage) | `chmod +x UrodLauncher-2.0.0-x86_64.AppImage` then `./UrodLauncher-2.0.0-x86_64.AppImage` |


<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm"><img src=".github/readme/download-fedora.png" alt="Fedora RPM — 2.0.0 Pre-Release" width="290"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz"><img src=".github/readme/download-nixos.png" alt="NixOS — 2.0.0 Pre-Release" width="290"></a>
</p>

NixOS: launch without installation with `nix --extra-experimental-features "nix-command flakes" run github:Yozekkk/urod-launcher/main`; after profile installation, run `urod-launcher` or use the application menu. Alternatively extract the Nix archive, enter its directory and replace the GitHub reference with `.`. The flake pins nixpkgs and the SHA-256 of the actual released DEB, patches its ELF paths and wraps GTK/WebKit dependencies. It repackages the verified release binary; it does not rebuild the Rust source. No global NixOS configuration changes are required.

Package checks: Windows silent NSIS installation; DEB installation on Ubuntu 22.04; RPM installation in Fedora; Pacman installation in Arch; AppImage extraction/AppRun and desktop-entry checks. The Nix package was built and its actual GUI/backend initialization verified on NixOS. Full interactive GUI/game testing on the other distributions/Windows is **not** claimed. Use a graphical desktop with WebKitGTK 4.1 support; other distribution versions were not individually tested. See [publication report](docs/RELEASE_2.0.0_VERIFICATION.md).

Backend responsibilities are split between the Tauri IPC adapters, `app-lib` authentication/session lifecycle and `launcher-core` game/content/process engine. Native credentials stay in the OS vault. See [architecture](docs/backend/ARCHITECTURE.md).

Source development uses Rust, Node.js 22, pnpm and WebKitGTK 4.1 on Linux. Run `pnpm install --frozen-lockfile`, `pnpm app:dev` or `pnpm app:build --bundles deb,rpm,appimage`. The prepared NixOS workspace includes `.vscode/` tasks and CodeLLDB F5 through `scripts/dev/`; these development wrappers require the local sibling `Skills and Readme/tools` environment, which is not distributed in Git. See [DEVELOPMENT.md](docs/DEVELOPMENT.md) and [RELEASE.md](docs/RELEASE.md).

Saved 2.0.0 verification: 21 frontend tests, 64 core tests and 41 desktop tests passed; 7 opt-in tests ignored. Clippy, formatting and release build passed. Native launcher/Minecraft/Fabric, screenshots, news and persistence were tested on NixOS. Microsoft/Ely.by live sign-in and Windows/macOS GUI are not claimed tested. The known GTK advisory and Vite chunk-size warning remain documented; automatic launcher updates stay disabled.

## FAQ

<details>
<summary>Does an Offline profile grant a Minecraft license?</summary>
<p>No. It works in single-player and on servers that accept Offline authentication.</p>
</details>

<details>
<summary>Is the community pack available?</summary>
<p>A verified Gorod Urodov pack manifest has not been published. You can create and launch your own packs.</p>
</details>

<details>
<summary>Do accounts, skins and settings survive restarts?</summary>
<p>In the previous version, an isolated native test completed 20 launches with 10 Offline accounts, 15 skins, separate history and 40 saved customization values. Microsoft and Ely.by live scenarios remain open. See the <a href="docs/TEST-REPORT.md">test report</a>.</p>
</details>

## Documentation and license

[Figma implementation map](docs/FIGMA_IMPLEMENTATION_MAP.md) · [Design system](docs/DESIGN_SYSTEM.md) · [Testing](docs/TESTING.md) · [Security review](docs/SECURITY_REVIEW.md) · [Graphics provenance](docs/GRAPHICS_AUDIT.md)

UrodLauncher derives from [NCreate Launcher](https://github.com/Yozekkk/ncreate-launcher) and modified parts of [Modrinth App](https://github.com/modrinth/code). Source is distributed under [GPL-3.0-only](LICENSE). Required author and license notices are preserved in [NOTICE.md](NOTICE.md) and [COPYING.md](COPYING.md). This project is not affiliated with Mojang or Microsoft.
