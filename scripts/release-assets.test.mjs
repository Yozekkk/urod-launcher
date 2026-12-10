import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { releaseNames, stageReleaseArtifact } from "./release-assets.mjs";

test("release stages exactly the three named packages and requires real files", () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "urod-release-test-"));
  try {
    const names = releaseNames("v1.0.0");
    const bundleRoot = path.join(root, "bundle");
    const outputDir = path.join(root, "assets");
    for (const [platform, folder, name] of [
      ["win32", "nsis", names.windows],
      ["linux-deb", "deb", names.debian],
      ["linux-arch", "arch", names.arch],
    ]) {
      fs.mkdirSync(path.join(bundleRoot, folder), { recursive: true });
      fs.writeFileSync(path.join(bundleRoot, folder, name), "package");
      stageReleaseArtifact({ tag: "v1.0.0", platform, bundleRoot, outputDir });
    }
    assert.deepEqual(
      fs.readdirSync(outputDir).sort(),
      [names.windows, names.debian, names.arch].sort(),
    );
    fs.rmSync(path.join(bundleRoot, "arch", names.arch));
    assert.throws(() =>
      stageReleaseArtifact({
        tag: "v1.0.0",
        platform: "linux-arch",
        bundleRoot,
        outputDir,
      }),
    );
    assert.throws(() => releaseNames("v1.0.0/../file"), /Invalid release tag/);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("pre-release tag preserves numeric installer versions for all five formats", () => {
  const names = releaseNames("v2.0.0-pre-release");
  assert.equal(names.windows, "UrodLauncher-Setup-2.0.0.exe");
  assert.equal(names.source, "UrodLauncher-v2.0.0-pre-release-source.tar.gz");
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "urod-pre-release-test-"));
  try {
    for (const [platform, folder, name] of [
      ["linux-rpm", "rpm", names.rpm],
      ["linux-appimage", "appimage", names.appimage],
    ]) {
      fs.mkdirSync(path.join(root, folder), { recursive: true });
      const file = path.join(root, folder, name);
      fs.writeFileSync(file, "");
      assert.throws(
        () =>
          stageReleaseArtifact({
            tag: "v2.0.0-pre-release",
            platform,
            bundleRoot: root,
            outputDir: path.join(root, "out"),
          }),
        /Empty/,
      );
      fs.writeFileSync(file, "fixture");
      stageReleaseArtifact({
        tag: "v2.0.0-pre-release",
        platform,
        bundleRoot: root,
        outputDir: path.join(root, "out"),
      });
      assert.equal(
        fs.readFileSync(path.join(root, "out", name), "utf8"),
        "fixture",
      );
    }
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test("Windows 2.0.1 pre-release stages NSIS and MSI with numeric versions", () => {
  const tag = "v2.0.1-pre-release";
  const names = releaseNames(tag);
  assert.equal(names.windows, "UrodLauncher-Setup-2.0.1.exe");
  assert.equal(names.msi, "UrodLauncher-2.0.1-x64.msi");
  assert.equal(names.source, "UrodLauncher-v2.0.1-pre-release-source.tar.gz");
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "urod-windows-release-"));
  try {
    fs.mkdirSync(path.join(root, "msi"));
    const file = path.join(root, "msi", names.msi);
    fs.writeFileSync(file, "fixture");
    stageReleaseArtifact({
      tag,
      platform: "win32-msi",
      bundleRoot: root,
      outputDir: path.join(root, "out"),
    });
    assert.equal(
      fs.readFileSync(path.join(root, "out", names.msi), "utf8"),
      "fixture",
    );
    fs.writeFileSync(file, "");
    assert.throws(
      () =>
        stageReleaseArtifact({
          tag,
          platform: "win32-msi",
          bundleRoot: root,
          outputDir: path.join(root, "out"),
        }),
      /Empty/,
    );
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
});
