<p align="center"><img src="apps/app/icons/128x128.png" alt="UrodLauncher logo" width="88"></p>
<p align="center"><img src=".github/readme/banner-en.png" alt="UrodLauncher — Minecraft launcher for Gorod Urodov" width="1200"></p>
<p align="center"><strong>Minecraft instances, mods, worlds and screenshots in one desktop app.</strong></p>
<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.9.9-pre-release"><img src="https://img.shields.io/badge/Windows-2.9.9_Pre--Release-c12926" alt="Windows 2.9.9 Pre-Release"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release"><img src="https://img.shields.io/badge/Linux-2.0.0_Pre--Release-333333" alt="Linux 2.0.0 Pre-Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-c12926" alt="GPL-3.0-only"></a>
  <a href="https://youtu.be/nso4jCQ3geQ"><img src="https://img.shields.io/badge/YouTube-2.9.9_promo-c12926?logo=youtube&logoColor=white" alt="2.9.9 promo on YouTube"></a>
</p>
<p align="center"><a href="README.md">Русский</a> · <a href="docs/RELEASE_NOTES_3.0.0.md">What's new in 3.0.0</a> · <a href="docs/README.md">Documentation</a> · <a href="https://github.com/Yozekkk/urod-launcher/issues">Report an issue</a></p>

UrodLauncher is the open-source Minecraft launcher of Gorod Urodov, built with Rust, Tauri 2 and Vue 3. It creates and runs Vanilla, Fabric, Forge, NeoForge and Quilt instances, installs mods, modpacks, resource packs and shaders from Modrinth, keeps your in-game screenshots in a gallery with a built-in editor and shows the game log right in the window.

<p align="center"><a href="docs/screenshots/2.9.9/library.png"><img src="docs/screenshots/2.9.9/library.png" alt="UrodLauncher 2.9.9 instance library" width="1000"></a></p>

## UrodLauncher 3.0.0

The new version in this branch: a New Year look, performance modes, a Microsoft sign-in fix and news without Telegram. The full list is in the [release notes](docs/RELEASE_NOTES_3.0.0.md) and [CHANGELOG](CHANGELOG.md).

- **New Year look.** Winter colours, falling snow and a sleigh every two to three minutes. Pick it in the customization list next to the other looks.
- **Snowballs and a snowman.** Roll a snowball with the mouse, throw it or break it. Balls stick together, and three stacked balls become a snowman.
- **Performance modes.** Minimal turns effects off, Standard keeps the usual transitions, High adds spring animations.
- **Microsoft sign-in.** Fixed saving the sign-in on Windows; error messages name the cause.
- **News without Telegram.** The feed loads from `gorodurodov.ru`, with the public Telegram page as a fallback.
- **Less memory.** A minimized window stops drawing its page, and gallery previews take less space.
- **Customization.** Looks are shown as a described list with the current one marked.

### 3.0.0 files for Windows

| File | Purpose |
| --- | --- |
| `UrodLauncher-Setup-3.0.0.exe` | Per-user NSIS installer with a Start Menu shortcut and the `urodlauncher` command. |
| `UrodLauncher-3.0.0-x64.msi` | All-users MSI installer; requires administrator rights. |
| `UrodLauncher-3.0.0.exe` | Standalone launcher, no installation. |

The [Windows build](docs/WINDOWS-BUILD.md) of this branch produces these files. The downloads below belong to the 2.9.9 release.

## UrodLauncher 2.9.9 Pre-Release

The previous version and the biggest interface update: a completely new interface, a reworked content section and a screenshot gallery with an editor. See the [release notes](docs/RELEASE_NOTES_2.9.9.md) and [CHANGELOG](CHANGELOG.md).

- **New interface.** Frameless window with its own controls, navigation history, an account switcher and a sidebar listing your instances with icons and running state.
- **Content section.** Mods, Modpacks, Resource packs and Shaders tabs; search filtered by instance, version, loader and category; a project page with compatibility and versions.
- **Instance page.** Content, files and single-player worlds in one place; toggle mods, add files, and watch the live Minecraft log next to the Play button.
- **Screenshot gallery.** Filter by instance, sorting, full-size viewer and "show in folder".
- **Screenshot editor.** Brush, eraser, blur, arrows, lines, rectangles, ellipses and triangles with fill, a colour wheel with HEX and recent colours, undo/redo and zoom.
- **Full HD export.** Saved copies, replacements, exports and clipboard copies are limited to 1920×1080 without cropping or stretching; the original file stays untouched unless you choose Replace.
- **Motion and micro-interactions.** Smooth page transitions, menus, tooltips, toasts and dialogs.
- **Skins.** Animated 3D model with capes, Steve/Alex detection and a saved skin library.
- **Fixes and optimisations.** Appearance settings apply on every screen again, Modrinth project icons load in one batch, unimplemented controls were removed instead of shown disabled, and mod descriptions no longer display authors' HTML comments.

## Download 2.9.9

For Windows 10 and 11 x64 we recommend **[UrodLauncher-Setup-2.9.9.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-Setup-2.9.9.exe)**.

| File | Purpose |
| --- | --- |
| [UrodLauncher-Setup-2.9.9.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-Setup-2.9.9.exe) | Per-user NSIS installer with a Start Menu shortcut and the `urodlauncher` command. |
| [UrodLauncher-2.9.9-x64.msi](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-2.9.9-x64.msi) | All-users installation; requires administrator rights. |
| [UrodLauncher-2.9.9.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-2.9.9.exe) | Portable app, no installation. |
| [UrodLauncher-2.9.9-standalone.zip](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-2.9.9-standalone.zip) | Portable GUI and CLI with licences. |
| [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/SHA256SUMS.txt) | Checksums for every release file. |

[2.9.9 release page](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.9.9-pre-release) · [All releases](https://github.com/Yozekkk/urod-launcher/releases)

### Supported systems

| System | Version | Packages |
| --- | --- | --- |
| Windows 10 / 11 x64 | **2.9.9 Pre-Release** | NSIS, MSI, portable EXE and ZIP |
| Debian, Ubuntu, Mint · Fedora · Arch · NixOS · AppImage | 2.0.0 Pre-Release | [DEB, RPM, PKG, Nix, AppImage](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) |

Linux packages for 2.9.9 have not been built or tested yet, so Linux stays on 2.0.0.

### Installing on Windows

1. Close the launcher if it is running.
2. Download and run `UrodLauncher-Setup-2.9.9.exe`. Windows may warn about an unknown publisher because packages are not Authenticode-signed yet; verify the file against `SHA256SUMS.txt`.
3. Open **UrodLauncher** from the Start Menu. A new PowerShell or CMD window provides `urodlauncher --version`, `urodlauncher fixer` and `urodlauncher logs`.

Updating from 2.2.x installs over the old version and keeps instances, worlds, accounts and settings. The game needs Java: the launcher finds installed versions and lets you choose a path in settings. WebView2 ships with Windows 10 and 11. Self-update is disabled for now.

## Screenshots

Every screenshot was taken in the installed 2.9.9 build on Windows.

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
- **Diagnostics.** A separate Debug Console window, `urodlauncher fixer` with a JSON report and `urodlauncher logs` in the terminal. Tokens and personal paths are kept out of reports.

## Known limitations

- Microsoft sign-in was tested with a real account in a local build with this fix. Licensed launch and skin changes on Minecraft services were not tested separately.
- Installing the 3.0.0 NSIS and MSI packages was not tested. The metadata and version of the 2.9.9 MSI were checked.
- Packages are not Authenticode-signed; self-update stays disabled until project keys exist.
- No Linux builds are published for 2.9.9, and 3.0.0 packages for Linux were not tested.

## For developers

You need Rust 1.95 MSVC and Visual Studio C++ Build Tools on Windows, Node.js 22+ and pnpm 10.30.3. Run `pnpm install --frozen-lockfile`, then `pnpm app:dev`. `pnpm app:build` produces the installers.

[Windows build](docs/WINDOWS-BUILD.md) · [Architecture](docs/backend/ARCHITECTURE.md) · [Testing](docs/TESTING.md) · [Diagnostics](docs/DIAGNOSTICS.md) · [Design system](docs/DESIGN_SYSTEM.md) · [Release process](docs/RELEASE.md)

## Release history

| Release | Highlights |
| --- | --- |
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
