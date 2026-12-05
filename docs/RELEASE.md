# UrodLauncher release process

Application/package metadata is 2.0.0; internal Rust libraries retain independent versions. The former main commit is preserved unchanged in release-1.0.0. The release tag must point to the checked `main` commit. Release notes: [RELEASE_NOTES_2.0.0.md](RELEASE_NOTES_2.0.0.md). The [readiness audit](STABLE_1.0.0_AUDIT.md) and [test report](TEST-REPORT.md) distinguish verified paths from known limitations.

## Required checks

```bash
pnpm install --frozen-lockfile
pnpm prepr:frontend:app
pnpm build
pnpm audit --prod
python3 scripts/check-readme-assets.py
node --test scripts/release-assets.test.mjs
node scripts/check-stage2-boundary.mjs
cargo fmt --package urod-launcher --package urod-app-lib --package urod-launcher-core --check
cargo check --locked -p urod-launcher -p urod-app-lib -p urod-launcher-core --all-targets
cargo clippy --locked -p urod-launcher -p urod-app-lib -p urod-launcher-core --all-targets --no-deps -- -D warnings
cargo test --locked -p urod-launcher -p urod-app-lib -p urod-launcher-core
```

Run the native GUI with isolated data at the minimum and standard window sizes. `check.yml` builds NSIS, DEB, RPM, AppImage and Arch packages using the verified Rust 1.95 toolchain (Arch uses its distribution toolchain). Its Windows job silently installs the NSIS package and checks the installed binary version; this is not a Windows GUI test. The Debian job installs the DEB and checks its desktop entry. The Arch job installs the PKG with pacman and checks its executable and desktop entry.

## Publication

1. The authorized 2.0.0 publication workflow runs when its build configuration changes on main, or via workflow_dispatch. It reuses check.yml and refuses publication if any required package/check job fails.
2. The workflow validates all five actual installers, archives corresponding GPL source and writes SHA256SUMS.txt. Only then it creates v2.0.0-pre-release at the exact workflow commit and publishes **UrodLauncher 2.0.0 Pre-Release** with prerelease=true. It refuses to overwrite an existing release.
3. Archive preservation is checked against the former main SHA. The old development branch is deleted only if its head is the already merged verified commit. No force push is used. Other tags, branches and the stable release are untouched.
4. Check public assets, their hashes and README links after publication. Add the Nix flake only with the real DEB hash and verify autoPatchelf/wrapping and native launch. Nix wraps the same released binary; it does not claim a fresh native source build.

The Fedora check installs the RPM in a Fedora container. AppImage extraction validates AppRun and its desktop entry. Neither container installation nor archive extraction proves a complete interactive GUI session. Keep those distinctions in README and the release report. The previously verified NixOS native GUI/game results remain in docs/backend/PRE-RELEASE-2.md.

Never substitute an NCreate signing key or claim that these packages are signed. The Tauri updater remains disabled because UrodLauncher has no signing key and update endpoint. Windows Authenticode signing is separate future work. Live account access and platform GUI checks not performed for this release are listed in the notes, not reported as passed.
