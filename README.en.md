<p align="center"><img src="apps/app/icons/128x128.png" alt="UrodLauncher logo" width="88"></p>
<p align="center"><img src=".github/readme/banner-en.png" alt="UrodLauncher — Minecraft launcher for Gorod Urodov" width="1200"></p>
<p align="center"><strong>Minecraft instances, mods, worlds and screenshots in one desktop app.</strong></p>
<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.1-pre-release"><img src="https://img.shields.io/badge/Windows-3.0.1_Pre--Release-c12926" alt="Windows 3.0.1 Pre-Release"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release"><img src="https://img.shields.io/badge/Linux-2.0.0_Pre--Release-333333" alt="Linux 2.0.0 Pre-Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-c12926" alt="GPL-3.0-only"></a>
  <a href="https://youtu.be/nso4jCQ3geQ"><img src="https://img.shields.io/badge/YouTube-2.9.9_promo-c12926?logo=youtube&logoColor=white" alt="2.9.9 promo on YouTube"></a>
</p>
<p align="center"><a href="README.md">Русский</a> · <a href="docs/RELEASE_NOTES_3.0.1.md">What's new in 3.0.1</a> · <a href="docs/README.md">Documentation</a> · <a href="https://github.com/Yozekkk/urod-launcher/issues">Report an issue</a></p>

UrodLauncher is the open-source Minecraft launcher of Gorod Urodov, built with Rust, Tauri 2 and Vue 3. It creates and runs Vanilla, Fabric, Forge, NeoForge and Quilt instances, installs mods, modpacks, resource packs and shaders from Modrinth, keeps your in-game screenshots in a gallery with a built-in editor and shows the game log right in the window.

<p align="center"><a href="docs/screenshots/2.9.9/library.png"><img src="docs/screenshots/2.9.9/library.png" alt="UrodLauncher 2.9.9 instance library" width="1000"></a></p>

## Download 3.0.1

**[Download the installer for Windows 10 and 11 x64](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-Setup-3.0.1.exe)**

| File | Purpose |
| --- | --- |
| [UrodLauncher-Setup-3.0.1.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-Setup-3.0.1.exe) | **Recommended.** Per-user installer with a Start Menu shortcut and the `urodlauncher` command. |
| [UrodLauncher-3.0.1-x64.msi](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-3.0.1-x64.msi) | All-users installation; requires administrator rights. |
| [UrodLauncher-3.0.1.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-3.0.1.exe) | The launcher as a single file, no installation. |
| [UrodLauncher-3.0.1-standalone.zip](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-3.0.1-standalone.zip) | The launcher and the `urodlauncher` command without installation, with licences. |
| [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/SHA256SUMS.txt) | File checksums. |

3.0.1 is a pre-release. The installers are not signed, so Windows may warn about an unknown publisher; verify the file against `SHA256SUMS.txt`.

[3.0.1 release page](https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.1-pre-release) · [All releases](https://github.com/Yozekkk/urod-launcher/releases) · [Linux: release 2.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release)

### Installation

1. Close the launcher if it is running.
2. Run `UrodLauncher-Setup-3.0.1.exe`.
3. Open **UrodLauncher** from the Start Menu.

### System requirements

- Windows 10 or 11 x64. WebView2 is usually already present.
- Java for the game: the launcher finds installed versions and lets you choose a path in settings.
- Linux: DEB, RPM, Arch, Nix and AppImage packages exist only for version 2.0.0.

## What's new in 3.0.1

- **New catalog.** A filter column, live search, pages and one-click installation into the selected instance.
- **Worlds and servers.** World backups, a server list with player counts and starting straight in a world or on a server.
- **Your own files.** Add mods, resource packs and shaders from the disk or by drag and drop.
- **An organised library.** Favourites, groups, notes, a compact grid and a version change for an existing instance.
- **A log with hints.** Search, filters and explanations of common crashes.
- **Personalization.** Four new looks, saved looks and a search for settings.
- **Quick search.** `Ctrl+K` finds an instance, a section or an action.

The full list is in the [release notes](docs/RELEASE_NOTES_3.0.1.md) and [CHANGELOG](CHANGELOG.md).

## Screenshots

Screenshots were taken in version 2.9.9 on Windows. They do not show the New Year look and the performance modes yet.

### Content section

<p align="center"><a href="docs/screenshots/2.9.9/content.png"><img src="docs/screenshots/2.9.9/content.png" alt="Modrinth mod catalog in the UrodLauncher 2.9.9 content section" width="1000"></a></p>

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/2.9.9/project.png"><img src="docs/screenshots/2.9.9/project.png" alt="Sodium project page with compatibility and versions" width="490"></a><br>**Project page: compatibility and versions** | <a href="docs/screenshots/2.9.9/instance.png"><img src="docs/screenshots/2.9.9/instance.png" alt="Instance content and Minecraft log" width="490"></a><br>**Instance content and game log** |

### Gallery and screenshot editor

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/2.9.9/gallery.png"><img src="docs/screenshots/2.9.9/gallery.png" alt="UrodLauncher 2.9.9 screenshot gallery" width="490"></a><br>**Gallery with instance filter** | <a href="docs/screenshots/2.9.9/editor.png"><img src="docs/screenshots/2.9.9/editor.png" alt="Screenshot editor with brush, shapes and colour picker" width="490"></a><br>**Editor: brush, shapes and colour picker** |

### Accounts and settings

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/2.9.9/accounts.png"><img src="docs/screenshots/2.9.9/accounts.png" alt="Microsoft, Ely.by and offline accounts" width="490"></a><br>**Microsoft, Ely.by and offline accounts** | <a href="docs/screenshots/2.9.9/settings.png"><img src="docs/screenshots/2.9.9/settings.png" alt="Game window and memory settings" width="490"></a><br>**Window and memory settings** |

## Features

- **Instances.** Vanilla, Fabric, Forge, NeoForge and Quilt; install, play, stop, rename, copy, delete and import `.mrpack`.
- **Modrinth.** Search mods, modpacks, resource packs and shaders matched to your game version and loader, installed with required dependencies.
- **Java and memory.** Detects installed Java, custom paths, a memory limit based on your RAM, window size and fullscreen per instance.
- **Accounts.** Microsoft, Ely.by and offline profiles, playtime statistics and launch history.
- **News.** The Gorod Urodov Telegram feed next to your library, available without Telegram too.
- **Appearance.** Themes, colours, font and scale, ready-made looks including a New Year one, and three performance modes.
- **Gallery and editor.** Screenshots filtered by instance; brush, blur, shapes, colours, undo and export up to Full HD without changing the original.
- **Skins.** A 3D model with capes and a saved skin library.
- **Diagnostics.** A separate Debug Console window, `urodlauncher fixer` with a JSON report and `urodlauncher logs` in the terminal. Tokens and personal paths are kept out of reports.

## Known limitations

- Microsoft sign-in was tested with a real account in a local build with this fix. Licensed launch and skin changes on Minecraft services were not tested separately.
- Installing the 3.0.1 NSIS and MSI packages was not tested. The MSI metadata and version were checked.
- Packages are not Authenticode-signed; self-update stays disabled until project keys exist.
- No Linux packages are published for 3.0.1.

## Building from source

You need Rust 1.95 MSVC and Visual Studio C++ Build Tools on Windows, Node.js 22+ and pnpm 10.30.3. Run `pnpm install --frozen-lockfile`, then `pnpm app:dev`. `pnpm app:build` produces the installers.

[Windows build](docs/WINDOWS-BUILD.md) · [Architecture](docs/backend/ARCHITECTURE.md) · [Testing](docs/TESTING.md) · [Diagnostics](docs/DIAGNOSTICS.md) · [Design system](docs/DESIGN_SYSTEM.md) · [Release process](docs/RELEASE.md)

## Release history

| Release | Highlights |
| --- | --- |
| [3.0.1 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.1-pre-release) | New catalog, worlds and servers, own files, quick search and personalization. |
| [3.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.0-pre-release) | New Year look, snowman, performance modes and the Microsoft sign-in fix. |
| [2.9.9 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.9.9-pre-release) | New interface, content section, screenshot gallery and editor. |
| [2.2.5 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.5-pre-release) | Debug Console, Fixer, CLI and PATH fixes. |
| [2.2.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.0-pre-release) | Vanilla, Fabric, Forge, NeoForge and Quilt instances, launch improvements. |
| [2.0.1 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release) | Windows Native Edition: MSVC, NSIS and MSI. |
| [2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) | New backend and Linux packages. |
| [1.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0) | First Stable; [sources](https://github.com/Yozekkk/urod-launcher/tree/release-1.0.0). |

## Official promo

<p align="center"><strong>UrodLauncher 2.9.9 Pre-Release — Official Promo</strong></p>
<p align="center"><a href="https://youtu.be/nso4jCQ3geQ"><img src="https://img.youtube.com/vi/nso4jCQ3geQ/maxresdefault.jpg" alt="Watch the UrodLauncher 2.9.9 Pre-Release promo on YouTube" width="860"></a></p>
<p align="center"><a href="https://youtu.be/nso4jCQ3geQ">Watch on YouTube</a></p>

## Licence

UrodLauncher is based on [NCreate Launcher](https://github.com/Yozekkk/ncreate-launcher) and modified components of [Modrinth App](https://github.com/modrinth/code). Licensed under [GPL-3.0-only](LICENSE); authorship and required notices are kept in [NOTICE.md](NOTICE.md) and [COPYING.md](COPYING.md). Not affiliated with Mojang or Microsoft.
