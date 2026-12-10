<p align="center"><img src="apps/app/icons/128x128.png" alt="UrodLauncher logo" width="80"></p>
<p align="center"><img src=".github/readme/banner-en.png" alt="UrodLauncher — Minecraft launcher for Gorod Urodov" width="1200"></p>
<p align="center"><strong>Your Minecraft instances, mods and worlds in one desktop app.</strong></p>
<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release"><img src="https://img.shields.io/badge/Windows-2.0.1_Pre--Release-c12926" alt="Windows 2.0.1 Pre-Release"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release"><img src="https://img.shields.io/badge/Linux-2.0.0_Pre--Release-333333" alt="Linux 2.0.0 Pre-Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-c12926" alt="GPL-3.0-only"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/actions/workflows/check.yml?query=branch%3Awindows%2F2.0.1-pre-release"><img src="https://github.com/Yozekkk/urod-launcher/actions/workflows/check.yml/badge.svg?branch=windows%2F2.0.1-pre-release" alt="CI checks"></a>
</p>
<p align="center"><a href="README.md">Русский</a> · <a href="docs/README.md">Documentation</a> · <a href="docs/RELEASE_NOTES_2.0.1.md">Release notes</a> · <a href="https://github.com/Yozekkk/urod-launcher/issues">Report an issue</a></p>

UrodLauncher is an open-source Minecraft launcher built with Rust, Tauri 2 and Vue 3. Create your own instances, select a game version and loader, install compatible Modrinth mods and manage the game from your library. **2.0.1 Windows Native Edition is a pre-release**, based on the verified Windows adaptation of 2.0.0.

## Download for Windows

For Windows 10/11 **x64**, start with **[UrodLauncher-Setup-2.0.1.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-Setup-2.0.1.exe)**.

| Package                                                                                                                | Purpose                                                        |
| ---------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| [NSIS EXE](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-Setup-2.0.1.exe) | Installs for the current user and adds a Start Menu shortcut.  |
| [MSI x64](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-2.0.1-x64.msi)    | Installs for all users; administrator privileges are required. |
| [All release files](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release)                          | Additional artifacts and source from the matching tag.         |
| [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/SHA256SUMS.txt)         | Checksums of the published files.                              |

Close the launcher, run the EXE installer, then open **UrodLauncher** from the Start Menu. The app uses WebView2; Minecraft also needs a suitable Java runtime, selectable in Settings. Updating does not require deleting instances or accounts. Packages are not Authenticode-signed; launcher auto-update is currently disabled.

## Download for Linux

**Linux remains on [2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release).** Linux 2.0.1 packages are not published or claimed ready.

| System                     | Download                                                                                                                     | Install                                                                   |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Debian, Ubuntu, Mint       | [DEB](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb)            | `sudo apt install ./UrodLauncher-2.0.0-amd64.deb`                         |
| Fedora                     | [RPM](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm)           | `sudo dnf install ./UrodLauncher-2.0.0-x86_64.rpm`                        |
| Arch, EndeavourOS, Manjaro | [PKG](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.pkg.tar.zst)   | `sudo pacman -U ./UrodLauncher-2.0.0-x86_64.pkg.tar.zst`                  |
| NixOS                      | [Nix archive](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz) | [2.0.0 verification and instructions](docs/RELEASE_2.0.0_VERIFICATION.md) |
| Other compatible Linux x64 | [AppImage](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.AppImage) | Make executable, then run.                                                |

[Linux 2.0.0 checksums](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/SHA256SUMS.txt).

## Features

- **Library:** custom Vanilla, Fabric, Forge, NeoForge and Quilt instances; game installation, launch and process stop.
- **Modrinth:** content search, game/loader compatibility, mod installation and required dependencies.
- **Gallery and news:** screenshots from instances, the YrodNews feed, article links and refresh.
- **Settings:** Java, memory and instance options, persisted across restarts.
- **Accounts and statistics:** multiple profiles, locally observed game time and launch history. Live Microsoft/Ely.by sign-in requires separate owner verification.

### Actual Windows 2.0.1 interface

<p align="center"><img src="docs/screenshots/windows-2.0.1/catalog.png" alt="Modrinth catalog in the installed native Windows 2.0.1 app" width="1000"></p>

| Library                                                                                                   | Gallery                                                                                                   |
| --------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/windows-2.0.1/library.png" alt="Installed launcher 2.0.1 library" width="520"> | <img src="docs/screenshots/windows-2.0.1/gallery.png" alt="Installed launcher 2.0.1 gallery" width="520"> |

Captured from the real native window. Only the application content area is published, excluding account details and personal instances. The [Windows QA report](docs/WINDOWS-QA-REPORT.md) separates historical 2.0.0 adaptation results from new 2.0.1 regression checks.

<details>
<summary>Other screens and interface history</summary>

These earlier captures used an isolated test profile. They document interface development and are not new Windows 2.0.1 test results.

| Library                                                                                             | Catalog                                                                                             |
| --------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/readme/library.png" alt="Historical native library capture" width="520"> | <img src="docs/screenshots/readme/catalog.png" alt="Historical native catalog capture" width="520"> |

| Accounts                                                                                           | Settings                                                                                      |
| -------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/readme/accounts.png" alt="Earlier test accounts interface" width="520"> | <img src="docs/screenshots/readme/settings.png" alt="Earlier settings interface" width="520"> |

| Skins                                                                                      | Customization                                                                                              |
| ------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/readme/skins.png" alt="Historical skins interface" width="520"> | <img src="docs/screenshots/readme/customization.png" alt="Historical customization interface" width="520"> |

</details>

## Pre-release limitations

MSI was built and its metadata validated, but installation is blocked by elevation requirements in the local QA session. Microsoft OAuth, token refresh, Minecraft entitlement, Ely.by and licensed skin application are not claimed verified. Offline profiles do not grant a Minecraft license. Official community editions need genuine manifests. Package signing and launcher auto-update remain disabled until project keys are available. See the [QA report](docs/WINDOWS-QA-REPORT.md) for scenario coverage and remaining dependency warnings.

## History

| Release                                                                                       | Milestone                                                                                                |
| --------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| [1.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0)                         | Preserved Stable release; [source](https://github.com/Yozekkk/urod-launcher/tree/release-1.0.0).         |
| [2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) | Backend separation, instance/content/process improvements and published Linux packages.                  |
| [2.0.1 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release) | Windows Native Edition: MSVC, NSIS/MSI, DPI-aware window fitting and Java launch without extra consoles. |

[All releases](https://github.com/Yozekkk/urod-launcher/releases) · [CHANGELOG](CHANGELOG.md). Historical branches `release-1.0.0` and `release/1.0.0-figma-stable` are preserved.

## Development

The `main` branch retains the Linux 2.0.0 application source; build Windows 2.0.1 from tag `v2.0.1-pre-release` or branch `windows/2.0.1-pre-release`.

Use Rust 1.95 MSVC and Visual Studio C++ Build Tools on Windows, Node.js 22+ and pnpm **10.30.3**. Start with `pnpm install --frozen-lockfile`, then `pnpm app:dev`. [Windows build](docs/WINDOWS-BUILD.md) · [Architecture](docs/backend/ARCHITECTURE.md) · [Release process](docs/RELEASE.md) · [Figma](docs/FIGMA_IMPLEMENTATION_MAP.md) · [Graphics provenance](docs/GRAPHICS_AUDIT.md).

UrodLauncher is derived from [NCreate Launcher](https://github.com/Yozekkk/ncreate-launcher) and modified [Modrinth App](https://github.com/modrinth/code) components. Licensed under [GPL-3.0-only](LICENSE); authorship and required notices remain in [NOTICE.md](NOTICE.md) and [COPYING.md](COPYING.md). Not affiliated with Mojang or Microsoft.
