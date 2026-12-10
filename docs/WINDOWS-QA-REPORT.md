# Windows QA

## 2.0.1 Pre-Release regression (2026-12-10)

Based on adaptation commit `fe74db12c21ea3ab2690c863173e4cca3506c63c`, with published main `5f085eb87a707660ca93dc48d8340c4fecd8630d` merged to preserve Linux/Nix work. The exact distribution source is tag `v2.0.1-pre-release`; publication verification is recorded separately after upload.

New automated tests: **147 PASS, 0 FAIL, 12 SKIPPED** (123 Rust, 21 frontend, 3 release staging tests; the 12 skipped Rust tests require explicit live-test opt-in). Frozen install, TypeScript, ESLint, Prettier, production frontend build, Rustfmt, Cargo Check and strict Clippy passed. Native MSVC release packaging produced new NSIS and MSI binaries with version 2.0.1.

New manual scenarios: **10 PASS, 0 FAIL, 1 BLOCKED, 3 SKIPPED**:

| Scenario                          | Status  | Observed evidence                                                                                                                                                         |
| --------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| NSIS upgrade from installed 2.0.0 | PASS    | Silent installer exit 0; installed ProductVersion/FileVersion 2.0.1                                                                                                       |
| User data preservation            | PASS    | Read-only digests of all nine SQLite application tables identical before/after upgrade; one account and one instance retained                                             |
| Start Menu and About              | PASS    | Native window launched through existing shortcut; About says 2.0.1 Pre-Release                                                                                            |
| Library                           | PASS    | Existing instance displayed; keyboard input into search produces correct empty filtered state                                                                             |
| Modrinth catalog                  | PASS    | Loading state resolves to real project cards with titles, authors and images                                                                                              |
| Telegram news                     | PASS    | Actual dated posts rendered, refresh clicked, images loaded; descending dates observed                                                                                    |
| Gallery                           | PASS    | Native empty state and sort selector rendered                                                                                                                             |
| Java settings                     | PASS    | Previously saved Java 21 installation path remains displayed and validated                                                                                                |
| Account statistics                | PASS    | Existing account's zero-session statistics render correctly; no account modified                                                                                          |
| Standalone EXE                    | PASS    | Only EXE copied outside build tree to a temporary directory, native window opens and About confirms 2.0.1; closed normally and installed app relaunched                   |
| MSI installation                  | BLOCKED | Package is per-machine (ALLUSERS=1), current session is not elevated; previous 2.0.0 attempt failed with error 1925. New MSI metadata validated, installation not claimed |
| Microsoft sign-in/license         | SKIPPED | Requires owner's interactive licensed account                                                                                                                             |
| Ely.by sign-in                    | SKIPPED | No owner sign-in performed                                                                                                                                                |
| New live Minecraft/loader matrix  | SKIPPED | Engine unchanged since documented 2.0.0 live matrix; not repeated for metadata/UI-label release                                                                           |

Combined counted tests/scenarios: **157 PASS, 0 FAIL, 1 BLOCKED, 15 SKIPPED**. Build/static-analysis gates are reported separately and are not added as extra test cases. The older 161-PASS adaptation result below is historical and is not added to this total.

Real desktop evidence is kept locally in ignored `artifacts/windows-qa/2.0.1/` (About, news, catalog, gallery, Java, statistics and standalone screenshots plus compiler logs). Public screenshots are direct captures of the native content region in `docs/screenshots/windows-2.0.1/`; Library deliberately has a search filter so private instance names are absent. No browser substitute or generated UI image was used. The Computer Use capture API timed out; native Win32 mouse/keyboard and screen capture were used as the authorized fallback. Display scaling remained 150%.

Standalone startup was verified on this Windows 10 x64 machine with WebView2 installed. It shares the normal application data directory and is not an isolated portable profile. Java is needed to launch Minecraft. Binaries are unsigned. No new performance improvement is claimed; measurements and security audit results below belong to the adaptation stage. Dependencies were not changed during the 2.0.1 version bump.

## Historical 2.0.0 Pre-Release QA

Source tag `v2.0.0-pre-release` resolves to `5a0b4fd12eba5ca02762c2ce877771c29e079e8e`. Work was performed on `windows/2.0.0-native` on Windows 10 Pro 22H2 x86_64 with MSVC, at 150% display scaling. The final commit SHA is reported at handoff; embedding a commit's own SHA in its contents is impossible.

## Changes and architecture

The three-crate boundary remains intact: Tauri IPC in `apps/app`, authentication and credential vault in `packages/app-lib`, and game/content installation in `packages/launcher-core`. Windows game Java and loader-processor commands now use `CREATE_NO_WINDOW`; Java arguments still pass through `Command` without a shell. Main-window saved state is restored on `window-ready`, then the non-maximized window is fitted to the physical monitor work area. A Windows Unicode/spaced-path regression test was added. The build script invokes the local Tauri CLI directly and names NSIS/MSI bundles consistently. CI adds Windows compilation, tests, Clippy, installed-window smoke test, bundling and checksums while retaining Linux jobs.

The owner Figma Library frame `3:1152` was inspected before the native window correction. No internal layout or assets were changed. Source provenance and GPL notices remain in place.

## Automated checks

| Check                                                        | Result             | Evidence                                                                                                 |
| ------------------------------------------------------------ | ------------------ | -------------------------------------------------------------------------------------------------------- |
| `pnpm install --frozen-lockfile` with pnpm 10.30.3           | PASS               | Frozen install completed                                                                                 |
| `pnpm prepr:frontend:app`                                    | PASS               | 21 frontend tests, TypeScript, ESLint, Prettier                                                          |
| `pnpm build`                                                 | PASS               | Production frontend built                                                                                |
| Cargo format, `check --all-targets`, strict Clippy           | PASS               | All three crates, Rust 1.95 MSVC; current `window-ready` code checked                                    |
| `cargo test --locked`                                        | PASS               | 123 passed, 0 failed, 12 ignored opt-in/live cases; targeted window test passed after last native change |
| Java path with spaces                                        | PASS               | Temurin 21 at `C:\Program Files\Eclipse Adoptium\jdk-21.0.13.10002-hotspot`                              |
| Release-version, release-assets and stage-2 boundary scripts | PASS               | Local script checks                                                                                      |
| `pnpm audit --prod`                                          | PASS               | No known vulnerable production dependencies after DOMPurify 3.5.0 update                                 |
| `cargo audit`                                                | PASS with warnings | No vulnerable lockfile packages; ten unmaintained/unsound/yanked warnings remain                         |
| `cargo deny check`                                           | PASS with warnings | Advisories, bans, licenses and sources pass; duplicate/yanked warnings remain                            |
| `pnpm app:build --bundles nsis,msi`                          | PASS               | Native EXE, NSIS and MSI built with final code                                                           |

The lockfile updates `quinn-proto` 0.11.18 → 0.11.19 and `quinn-udp` 0.5.15 → 0.5.16; these packages had advisories and `cargo tree --target all -e all` found no active path from the application. Cargo regenerated some platform dependency references without changing other package versions.

## Real desktop and installer checks

The original tagged NSIS asset was downloaded to a temporary directory, checked against its published SHA-256, installed solely for baseline comparison, then removed through its own uninstaller. No older UrodLauncher was registered before this test. Earlier adaptation installers were likewise uninstalled before the final clean NSIS installation. All tested uninstalls returned 0; application registration and binary disappeared while `%LOCALAPPDATA%\urod-launcher` user data remained. The final NSIS returned 0, registered version 2.0.0, installed the EXE, and created a Start Menu shortcut. The installed app was launched from that shortcut.

Native physical mouse and keyboard interaction covered Library, Content, Gallery, Accounts, Settings, creation, renaming and deletion of a test instance, Modrinth search text entry, compatibility dialog, maximization, minimization, taskbar restoration and four restart cycles. Only the test instance was deleted; the pre-existing account and instance remain. The Gallery empty state and content compatibility warning rendered correctly. The `sodium` search results matched a direct request to Modrinth with the same query and `newest` index; seemingly unrelated titles are returned by Modrinth itself. The installed app detected Temurin 21, saved its path through settings IPC, and displayed the same path after restart; the `settings` SQLite row was checked for the Java 21 path only.

A separate disposable `Windows QA Fabric 1211` instance was created through the installed native GUI with Minecraft 1.21.1 and Fabric 0.20.1. The GUI downloaded and installed the game (progress reached 788.2 MB and the button changed to Play). From that instance's `Добавить файлы` route, the compatible Sodium `mc1.21.1-0.8.13-fabric` was installed from Modrinth. The modal named the disposable Fabric instance before confirmation; the existing user instance was not selected. Sodium appeared as an installed mod in the instance, then its remove dialog deleted it and restored the empty content state. The disposable instance was subsequently deleted through its own confirmation dialog; the library again showed only the pre-existing user instance. Evidence: `gui-fabric-install-progress-150s.png`, `gui-fabric-sodium-target-dialog.png`, `gui-fabric-instance-sodium-installed.png`, `gui-fabric-sodium-removed.png`, and `gui-fabric-instance-deleted.png` in `artifacts/windows-qa/`.

At 150% DPI, the final restored window rect after startup settled at `19,8–1901,1026` in the monitor work area `0,0–1920,1034`. A previous immediate HWND measurement had appeared oversized, but a second measurement after three seconds showed the earlier build already fitted; the early sample was premature. The final installed build remained within bounds after four real restarts. Screenshots are local in `artifacts/windows-qa/`: `final-installed-startmenu.png`, `final-content.png`, `final-gallery.png`, `final-accounts.png`, `final-settings.png`, `final-new-build-modal.png`, `final-created-test-build.png`, `final-test-build-name-saved.png`, `final-delete-confirmation.png`, `final-test-build-deleted.png`, `final-maximized.png`, `final-taskbar-restored.png`, `final-java21-persisted-after-correct-save.png`, and `final-running-library.png`. These local files can show the owner's existing account name and are intentionally not committed.

The MSI metadata reports ProductName UrodLauncher, ProductVersion 2.0.0 and `ALLUSERS=1`. Its silent per-machine install exited 1603 with Windows Installer error 1925: this non-elevated session cannot install for all users and silent mode cannot request UAC credentials. The package was not installed or uninstalled through MSI. NSIS final installation remains in place. No UAC or security feature was bypassed.

A final binary identity check compared the installed NSIS EXE with `target/release/UrodLauncher.exe`. Their lengths match, and exactly three bytes differ in Tauri's embedded bundle-type marker: `UNK` in the standalone file becomes `NSS` in the installed NSIS file, as specified by `tauri-utils` 2.10.0. The installed EXE hash is `DBBDC831E3A367AF53FE1C6560625B4F13514AF950554373A07F204B615200CE`. The checksum table below records the standalone build artifact, so this package-specific hash difference is expected.

## Live game tests and performance

The opt-in Vanilla 1.21.1 test installed actual Minecraft files under `%TEMP%\urod-live-qa-1211`, launched a real Java 21 game PID, kept it running for its test interval, then stopped it successfully. Elapsed time was 213.56 s, including download, install, launch and stop. The separate five-loader network/launch matrix passed in 689.36 s: Vanilla, Forge 52.1.21, NeoForge 21.1.268, Fabric 0.20.1 and Quilt 0.31.0-beta.6 each installed, launched a Java game PID, remained running for the test interval and stopped. No player instance or saved world was touched; no Java process remained afterward. The game tests use a dedicated temporary test root and an offline test identity, so they do not prove Microsoft entitlement.

Five installed-launch samples measured time from invoking the Start Menu shortcut to the first nonzero native HWND: 1350 ms, 252 ms, 223 ms, 235 ms and 256 ms. These are warm/cold mixed samples and do not measure WebView content readiness. Five UI Automation section transitions reached their destination heading in 117, 37, 26, 19 and 22 ms (median 26 ms); network content may settle later. A ten-second idle sample of the launcher and its WebView2 child processes used approximately 440.5 MB working set and recorded 0% CPU at the sample resolution. The NSIS is 7,339,830 bytes and MSI 9,859,072 bytes. No performance gain is claimed because no matched before/after benchmark was made.

## Test accounting

There are **147 unique automated test functions PASS, 0 FAIL and 9 SKIPPED**: 21 frontend tests, 123 Rust tests in the normal suite, and three formerly ignored tests explicitly run for installed Java, live Vanilla and the five-loader matrix. The five loader cases are subcases of one matrix test function; all five passed. The nine remaining ignored cases were not run.

The following **25 manual verification scenarios** have **14 PASS, 0 FAIL, 5 BLOCKED and 6 SKIPPED**. Combined with automated functions, the recorded total is **161 PASS, 0 FAIL, 5 BLOCKED and 15 SKIPPED**; gates such as Clippy/build/audits are reported separately above, not counted as test functions.

| Manual scenario                                            | Result                                 |
| ---------------------------------------------------------- | -------------------------------------- |
| Tagged baseline verification and normal uninstall          | PASS                                   |
| Final NSIS installation, version registration and shortcut | PASS                                   |
| Start Menu launch and four restart cycles                  | PASS                                   |
| Native window fit at 150% DPI                              | PASS                                   |
| Library/Content/Gallery/Accounts/Settings navigation       | PASS                                   |
| Test-instance create, rename and delete                    | PASS                                   |
| Modrinth `sodium` search and API comparison                | PASS                                   |
| Content compatibility dialog and warning                   | PASS                                   |
| Gallery empty state                                        | PASS                                   |
| Maximize, minimize and taskbar restore                     | PASS                                   |
| Java 21 detection, save and persistence after restart      | PASS                                   |
| MSI metadata, hashes and unsigned status                   | PASS                                   |
| MSI per-machine installation in non-elevated session       | BLOCKED — Windows Installer 1925       |
| MSI uninstall                                              | BLOCKED — MSI installation unavailable |
| Microsoft OAuth and Minecraft entitlement                  | BLOCKED — owner login required         |
| Ely.by login and licensed skins                            | BLOCKED — owner account required       |
| Official-edition installation                              | BLOCKED — manifests unavailable        |
| DPI 100% and 125%                                          | SKIPPED — desktop fixed at 150%        |
| Multiple monitors                                          | SKIPPED — one display available        |
| GUI Fabric 1.21.1 game installation                        | PASS                                   |
| GUI Sodium install and removal in disposable instance      | PASS                                   |
| GUI resource packs, shader packs and modpacks              | SKIPPED — not exercised                |
| Gallery display with a real screenshot                     | SKIPPED — existing library has none    |
| Live download cancellation and retry                       | SKIPPED — not exercised                |
| Long soak and isolated filesystem throughput               | SKIPPED — not measured                 |

## Package and security status

| Artifact                                                  | SHA-256                                                            |
| --------------------------------------------------------- | ------------------------------------------------------------------ |
| `target/release/bundle/nsis/UrodLauncher-Setup-2.0.0.exe` | `6669E0F2BFA78A7B0709D195D8BA9B5BB93CCA2132328C4762AC0392DDDE08B6` |
| `target/release/bundle/msi/UrodLauncher-2.0.0-x64.msi`    | `D5413501131DCCD5433BF6483E1EFB53E47E04AB6BE9B084F4094823EF800036` |
| `target/release/UrodLauncher.exe`                         | `7419AF4227AB3953238B637EF140BAF06D4B689CE77B6DBDDDDE1FB7CEA00FA9` |

The release build excludes the development IPC bridge via `debug_assertions`. Microsoft tokens are designed to stay in the Windows native credential store; this QA did not use real credentials. Existing path and ZIP traversal/link protections remain active. `Get-AuthenticodeSignature` returned `NotSigned` for all three artifacts because the project has no Authenticode certificate; updater signing and endpoints remain disabled. The release remains 2.0.0 Pre-Release.

## Coverage limits

Real Microsoft OAuth, Xbox entitlement, token refresh, Ely.by login and licensed skin operations require owner participation and were not claimed. Official editions need genuine UrodLauncher manifests. Other mods, shader packs, resource packs and modpacks, cancellation/retry of real network downloads, gallery image rendering with real screenshots, DPI 100%/125%, multiple monitors, drag and drop, long soak and per-operation filesystem throughput were not exercised in this session. Fixture and Rust unit tests cover several of these code paths but do not replace native end-to-end proof.
