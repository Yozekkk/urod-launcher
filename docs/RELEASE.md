# Release process

This process and the workflow descriptions below apply to the Windows release tag/branch. Main retains the Linux 2.0.0 application and workflows; its release overview is updated separately. Windows application metadata on `v2.0.1-pre-release` is 2.0.1. Internal Rust libraries keep independent versions. The Nix definition remains pinned to the published Linux 2.0.0 DEB and its real checksum; it is not a Linux 2.0.1 build.

1. Work on `windows/2.0.1-pre-release`, based on the completed Windows adaptation. Preserve existing tags and historical branches.
2. Run the required frontend, Rust, release-version, release-assets and README checks; see [Windows build](WINDOWS-BUILD.md). Run real native installed-app QA, including user-data preservation.
3. Commit the final sources and rebuild `pnpm app:build --bundles nsis,msi` from that exact commit. Archive source with `git archive` and checksum every published file. Test a standalone EXE outside the build directory before offering it; document WebView2 requirements and include GPL notices in the companion ZIP.
4. Push the branch, verify its remote SHA, and create `v2.0.1-pre-release` at the build commit. Do not move an existing tag.
5. Publish a GitHub Pre-Release with verified artifacts and `SHA256SUMS.txt`; refuse existing releases/assets. Download published files again and verify their hashes and source archive.

`check.yml` runs Linux checks/packages and calls reusable `windows.yml`. Windows runs all three Rust crates, frontend checks, NSIS/MSI packaging, native installed-window smoke testing and metadata/checksum validation. `release.yml` is an explicit manual workflow on a version-matched pre-release tag, reuses Windows checks and publishes Windows installers plus exact tagged source. It no longer publishes merely because a workflow file changes on main, and never deletes historical branches. The standalone EXE/companion ZIP are additional locally verified artifacts; automated publication does not claim their portable validation.

Do not treat CI native-window creation as a complete interactive UI test. Local screenshot evidence and live Microsoft/Ely.by limits are in [Windows QA](WINDOWS-QA-REPORT.md). No signing key or updater endpoint is configured. Linux packaging jobs remain available, but this Windows release does not publish Linux 2.0.1 binaries.
