# Windows architecture, 2.0.0 Pre-Release

Source tag `v2.0.0-pre-release`, commit `5a0b4fd12eba5ca02762c2ce877771c29e079e8e`. Target: `x86_64-pc-windows-msvc`. The existing three-crate boundary remains: Tauri IPC in `apps/app`, authentication and native vault in `packages/app-lib`, and game/content installation in `packages/launcher-core`. Vue 3 lives in `apps/app-frontend`.

## Native integrations

- `Store::new` uses `dirs::data_local_dir()/urod-launcher` for isolated metadata and SQLite WAL. `Store::game_directory` uses `dirs::data_dir()/.minecraft/urodlauncher` on Windows and preserves existing instance paths. These directories are user data and must not be deleted during upgrades.
- Microsoft credentials use `keyring` with `windows-native`; the UI receives public account metadata, never tokens. Offline/Ely.by behavior remains as implemented. Real Microsoft entitlement and OAuth require owner participation.
- The Tauri release binary uses the Windows GUI subsystem. Java probe, loader processors and game launch use `CREATE_NO_WINDOW` on Windows; their arguments are passed through `Command`, avoiding shell interpolation. Linux launch behavior is unchanged.
- Managed Java selects Mojang's `windows-x64` manifest, verifies download hashes and architecture, and accepts an explicit executable path containing spaces. App data, Java and instance paths are handled with `PathBuf`.
- Local and remote file names go through the existing `path-util` Windows device-name and traversal rules, plus `files::safe_relative` checks. Native archive extraction rejects traversal and links. Windows Unicode and spaced path behavior has a native regression test.
- The installed app uses WebView2, native dialogs, opener, window-state and single-instance plugins. The development IPC bridge is compiled only with debug assertions and is absent from release handlers.
- On `window-ready`, the app restores the saved main-window size, position and maximized state, then compares its physical outer size with the current monitor. A non-maximized window shrinks only when needed, leaving space for the taskbar; an out-of-bounds position is recentered. The owner's Figma Library frame `3:1152` is 1280×720; no internal screen geometry or assets were altered.

## Limits inherited from 2.0.0

Official editions need real UrodLauncher manifests. Updater endpoints and signing keys are absent, so application updates remain disabled. Live Microsoft/Ely.by authorization, licensed skin upload and every Minecraft loader/version combination cannot be claimed from fixture tests.

Build and verification results are in [WINDOWS-QA-REPORT.md](WINDOWS-QA-REPORT.md) and [WINDOWS-BUILD.md](WINDOWS-BUILD.md).
