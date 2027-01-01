# Changelog

## 3.0.1 — New catalog, worlds and servers, own files and personalization

- Catalog rebuilt after the Modrinth App browser: a filter column with several versions, loaders and categories at once and exclusions, live search, pages, project cards of equal height with statistics next to a large install button, one-click installation into the selected instance, and a dialog that installs into any compatible instance or a new one (see `NOTICE.md`).
- Library: favourites, groups, notes, a compact grid, desktop shortcuts and a change of the Minecraft version or loader of an existing instance. A copied instance keeps its worlds, icon and settings.
- Worlds: backups, restoring beside the current world and deletion to the launcher trash. Servers: the game's own server list with player counts. The game can start straight in a world (Minecraft 1.20+) or on a server.
- Own files: mods, resource packs and shaders from the disk or by drag and drop, a search for files added by hand, and enabling or disabling of the shown mods together. Import of Prism Launcher and MultiMC archives.
- Extra Java arguments for one instance with ready-made sets; arguments that would run foreign code are refused.
- Instance log: search, filters, hints for common crashes and sharing on mclo.gs after a confirmation, without nicknames and tokens.
- Disk space section with cleaning of the launcher trash and old logs. The launcher window can stay, minimize or hide while the game runs.
- Personalization: four new looks, more backgrounds, patterns, colours, card styles and transitions, saved looks, a random look and a search for settings.
- Quick search of instances, sections and actions with Ctrl+K.
- Version 3.0.1 across the app, Tauri, Cargo and Arch packaging.

See [3.0.1 release notes](docs/RELEASE_NOTES_3.0.1.md).

## 3.0.0 — New Year look, performance modes and sign-in fix

- New Year look: winter colours over the dark or light theme, falling snow and a sleigh with a reindeer every two to three minutes. It is an item of the look list in the customization and keeps the other settings.
- Snowballs: drag on an empty place to roll a crumpled ball, then drop, throw or click it. Balls stick on top of or beside each other; three stacked balls become a snowman that melts after about ten minutes. Snow never takes clicks from controls or text and stops while the window is not focused.
- Performance section in the settings: Minimal (no animations, transitions, blur or snow), Standard (the previous behaviour, default) and High (spring dialogs, card cascade, growing pressed elements, more snow). Reduced motion settings win over High.
- Microsoft sign-in on Windows: credentials longer than the 2560-byte Credential Manager limit are split across several items of the same vault. An interrupted save keeps the previous credentials, and items from earlier versions stay readable.
- Microsoft sign-in errors distinguish a missing licence, a missing game profile, an Xbox Live refusal, a network failure and a server refusal.
- News come from `gorodurodov.ru` for players without access to Telegram, with the public Telegram page as a fallback. Line breaks and video previews are kept, quoted replies are ignored and the feed fills its column.
- Memory: a minimized or hidden window stops drawing its page and lowers its memory target (Windows), gallery previews are JPEG instead of PNG, and the instance log redraws only when its text changed.
- The customization shows looks as a described list with the current one marked and adds the default look. Changing a look keeps the performance mode.
- Version 3.0.0 across the app, Tauri, Cargo and Arch packaging.

See [3.0.0 release notes](docs/RELEASE_NOTES_3.0.0.md).

## 2.9.9 Pre-Release — new interface, content and screenshot editor

- New shell: frameless window with its own controls, history buttons and account switcher; the sidebar lists the user's instances with icons, running state and a context menu.
- Content section reworked: Mods, Modpacks, Resource packs and Shaders tabs, search with instance, version, loader and category filters, and a project page with compatibility and versions.
- Instance page: content, files and single-player worlds, mod toggles, added files and the live Minecraft log next to Play. Modrinth project icons are requested in one batch.
- Library search, sorting and filters by loader, version and state; redesigned accounts, statistics, settings and dialogs.
- Screenshot gallery: instance filter, sorting, full-size viewer and show in folder.
- Built-in screenshot editor: brush, eraser, blur, arrows, lines, rectangles, squares, ellipses, circles and triangles with optional fill, colour wheel with HEX, presets and recent colours, undo/redo and zoom. Save a copy, replace, export or copy to the clipboard.
- Edited screenshots are limited to Full HD (1920 on the long side, 1080 on the short side) in the interface and again in Rust before writing; aspect ratio is kept, smaller images are not upscaled and originals change only through an explicit Replace.
- New animations and micro-interactions for page transitions, menus, tooltips, toasts and dialogs.
- Skins: animated 3D model, capes, Steve/Alex detection, editor and saved library, adapted from Modrinth App (see `NOTICE.md`).
- Personal settings (theme, accent, font, scale, background, density) apply to every screen again.
- Controls that had no implementation were removed instead of being shown disabled: synchronization, Java arguments and environment, launch commands, anonymous reports, cache clearing and the write limit.
- Mod descriptions no longer show authors' HTML comments as text.
- Version 2.9.9 across the app, Tauri, Cargo and Arch packaging.

See [2.9.9 release notes](docs/RELEASE_NOTES_2.9.9.md).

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
