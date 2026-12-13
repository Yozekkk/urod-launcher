# Changelog

## 2.2.5 Pre-Release — Windows Debug Console and Fixer

- Separate, resizable Debug Console window with live sanitized frontend, backend, IPC and game events, filtering, copy and export.
- Native PowerShell/CMD CLI with `fixer`, JSON reports, `logs`, shared ASCII banner and persistent bounded diagnostics.
- Improved CLI PATH registration for Windows upgrades: current installation is prioritized, stale UrodLauncher entries are removed, and NSIS reports registration failures. MSI prepends its installation directory to system PATH.
- The JSON export displays its timestamped filename and absolute path. Existing game data and upstream GPL notices remain untouched.

See [2.2.5 release notes](docs/RELEASE_NOTES_2.2.5.md) for measured verification and limitations.

## 2.0.1 Pre-Release — Windows Native Edition

- Native Windows x86_64 MSVC packaging with NSIS and MSI, consistent 2.0.1 metadata and Start Menu integration.
- Includes the Windows adaptation: Java child processes use `CREATE_NO_WINDOW`, saved windows fit the current monitor work area, and Windows Unicode/spaced paths have regression coverage.
- About dialog identifies this release as Pre-Release. Skin requests derive their User-Agent version from Cargo metadata.
- Windows checks and packaging are reusable; publication requires an existing matching tag and refuses an existing release. Linux CI jobs and published 2.0.0 Linux packages are preserved.
- Russian/English README now distinguish Windows 2.0.1 from Linux 2.0.0, link downloads and checksums, and include real native screenshots and a documentation index.
- Inherited dependency fixes: DOMPurify 3.5.0 and narrowly updated inactive quinn lockfile packages. No broad dependency upgrade.

See [release notes](docs/RELEASE_NOTES_2.0.1.md) and [Windows QA](docs/WINDOWS-QA-REPORT.md) for verified scope and limits.

## 2.0.0 Pre-Release

Backend boundaries, game/content/session handling and published Linux packages. Original tag: `v2.0.0-pre-release`, commit `5a0b4fd12eba5ca02762c2ce877771c29e079e8e`. [Release notes](docs/RELEASE_NOTES_2.0.0.md).

## 1.0.0

Historical Stable release, preserved in `v1.0.0`, `release-1.0.0` and `release/1.0.0-figma-stable`. [Published release](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0).
