import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, test } from "node:test";

const SCRIPT = resolve("scripts/updater-manifest.mjs");
const ROOT = mkdtempSync(join(tmpdir(), "noxglow-manifest-"));

after(() => rmSync(ROOT, { recursive: true, force: true }));

function run(args, options = {}) {
  return spawnSync(process.execPath, [SCRIPT, ...args], {
    encoding: "utf8",
    env: { ...process.env, ...options.env },
  });
}

function fixture(name, files) {
  const dir = join(ROOT, name);
  for (const [relative, content] of Object.entries(files)) {
    const path = join(dir, relative);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
  }
  return dir;
}

const ALL_TARGETS = {
  "nsis/Noxglow_0.1.0_x64-setup.exe": "installer",
  "nsis/Noxglow_0.1.0_x64-setup.exe.sig": "signature-windows\n",
  "macos/Noxglow.app.tar.gz": "bundle",
  "macos/Noxglow.app.tar.gz.sig": "signature-macos\n",
  "appimage/Noxglow_0.1.0_amd64.AppImage": "image",
  "appimage/Noxglow_0.1.0_amd64.AppImage.sig": "signature-linux\n",
};

test("builds the manifest for every platform with signatures and urls", () => {
  const dir = fixture("all", ALL_TARGETS);
  const out = join(dir, "latest.json");
  const result = run([
    "--bundle-dir",
    dir,
    "--base-url",
    "https://example.test/releases/download/v0.1.0/",
    "--version",
    "v0.1.0",
    "--require-all",
    "--out",
    out,
  ]);
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.equal(manifest.version, "0.1.0");
  assert.deepEqual(Object.keys(manifest.platforms).sort(), [
    "darwin-aarch64",
    "linux-x86_64",
    "windows-x86_64",
  ]);
  assert.equal(
    manifest.platforms["windows-x86_64"].url,
    "https://example.test/releases/download/v0.1.0/Noxglow_0.1.0_x64-setup.exe",
  );
  assert.equal(manifest.platforms["windows-x86_64"].signature, "signature-windows");
  assert.equal(
    manifest.platforms["darwin-aarch64"].url,
    "https://example.test/releases/download/v0.1.0/Noxglow.app.tar.gz",
  );
  assert.equal(manifest.platforms["darwin-aarch64"].signature, "signature-macos");
  assert.equal(
    manifest.platforms["linux-x86_64"].url,
    "https://example.test/releases/download/v0.1.0/Noxglow_0.1.0_amd64.AppImage",
  );
  assert.equal(manifest.platforms["linux-x86_64"].signature, "signature-linux");
});

test("reads the notes file into the manifest", () => {
  const dir = fixture("notes", ALL_TARGETS);
  const notes = join(dir, "notes.md");
  writeFileSync(notes, "Notas de la version\n");
  const out = join(dir, "latest.json");
  const result = run([
    "--bundle-dir",
    dir,
    "--base-url",
    "https://example.test",
    "--version",
    "0.1.0",
    "--notes",
    notes,
    "--out",
    out,
  ]);
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.equal(manifest.notes, "Notas de la version");
});

test("require-all fails when a platform has no signed installer", () => {
  const dir = fixture("partial", {
    "nsis/Noxglow_0.1.0_x64-setup.exe": "installer",
    "nsis/Noxglow_0.1.0_x64-setup.exe.sig": "signature-windows",
  });
  const out = join(dir, "latest.json");
  const strict = run([
    "--bundle-dir",
    dir,
    "--base-url",
    "https://example.test",
    "--require-all",
    "--out",
    out,
  ]);
  assert.notEqual(strict.status, 0);
  assert.match(strict.stderr, /missing signed installer for darwin-aarch64, linux-x86_64/);
  const partial = run(["--bundle-dir", dir, "--base-url", "https://example.test", "--out", out]);
  assert.equal(partial.status, 0, partial.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.deepEqual(Object.keys(manifest.platforms), ["windows-x86_64"]);
});

test("target limits the manifest and require-all to one platform", () => {
  const dir = fixture("single", ALL_TARGETS);
  const out = join(dir, "latest.json");
  const result = run([
    "--bundle-dir",
    dir,
    "--base-url",
    "https://example.test",
    "--target",
    "linux-x86_64",
    "--require-all",
    "--out",
    out,
  ]);
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.deepEqual(Object.keys(manifest.platforms), ["linux-x86_64"]);
});

test("skips unsigned installers and picks the newest signed one", () => {
  const dir = fixture("newest", {
    "nsis/Noxglow_0.0.9_x64-setup.exe": "old",
    "nsis/Noxglow_0.0.9_x64-setup.exe.sig": "signature-old",
    "nsis/Noxglow_0.1.0_x64-setup.exe": "new",
    "nsis/Noxglow_0.1.0_x64-setup.exe.sig": "signature-new",
    "nsis/Noxglow_0.2.0_x64-setup.exe": "unsigned",
  });
  const oldTime = new Date("2026-01-01T00:00:00Z");
  const newTime = new Date("2026-02-01T00:00:00Z");
  utimesSync(join(dir, "nsis/Noxglow_0.0.9_x64-setup.exe"), oldTime, oldTime);
  utimesSync(join(dir, "nsis/Noxglow_0.1.0_x64-setup.exe"), newTime, newTime);
  utimesSync(join(dir, "nsis/Noxglow_0.2.0_x64-setup.exe"), newTime, newTime);
  const out = join(dir, "latest.json");
  const result = run(["--bundle-dir", dir, "--base-url", "https://example.test", "--out", out]);
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.equal(manifest.platforms["windows-x86_64"].url, "https://example.test/Noxglow_0.1.0_x64-setup.exe");
  assert.equal(manifest.platforms["windows-x86_64"].signature, "signature-new");
});

test("flat artifacts from the merged download build the release manifest with the notes", () => {
  const dir = fixture("flat", {
    "Noxglow_0.1.0_x64-setup.exe": "installer",
    "Noxglow_0.1.0_x64-setup.exe.sig": "signature-windows",
    "Noxglow_0.1.0_x64_en-US.msi": "msi",
    "Noxglow.app.tar.gz": "bundle",
    "Noxglow.app.tar.gz.sig": "signature-macos",
    "Noxglow_0.1.0_amd64.AppImage": "image",
    "Noxglow_0.1.0_amd64.AppImage.sig": "signature-linux",
    "noxglow-bridge-0.5.13.zip": "extension",
  });
  const out = join(dir, "latest.json");
  const result = run([
    "--bundle-dir",
    dir,
    "--base-url",
    "https://github.com/ShadowDark696/noxglow/releases/download/v0.1.0",
    "--version",
    "v0.1.0",
    "--notes",
    ".github/release-notes.md",
    "--require-all",
    "--out",
    out,
  ]);
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.equal(manifest.version, "0.1.0");
  assert.equal(manifest.notes, readFileSync(".github/release-notes.md", "utf8").trim());
  assert.deepEqual(Object.keys(manifest.platforms).sort(), [
    "darwin-aarch64",
    "linux-x86_64",
    "windows-x86_64",
  ]);
  assert.equal(
    manifest.platforms["windows-x86_64"].url,
    "https://github.com/ShadowDark696/noxglow/releases/download/v0.1.0/Noxglow_0.1.0_x64-setup.exe",
  );
});

test("takes the base url from the environment when the flag is absent", () => {
  const dir = fixture("env", ALL_TARGETS);
  const out = join(dir, "latest.json");
  const result = run(["--bundle-dir", dir, "--version", "0.1.0", "--out", out], {
    env: { NOXGLOW_UPDATER_BASE_URL: "https://env.example.test/releases/" },
  });
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(out, "utf8"));
  assert.equal(
    manifest.platforms["windows-x86_64"].url,
    "https://env.example.test/releases/Noxglow_0.1.0_x64-setup.exe",
  );
});

test("missing base url and empty bundle fail clearly", () => {
  const empty = fixture("empty", {});
  const noBase = run(["--bundle-dir", empty, "--version", "0.1.0"]);
  assert.notEqual(noBase.status, 0);
  assert.match(noBase.stderr, /missing --base-url or NOXGLOW_UPDATER_BASE_URL/);
  const noFiles = run(["--bundle-dir", empty, "--base-url", "https://example.test"]);
  assert.notEqual(noFiles.status, 0);
  assert.match(noFiles.stderr, /no signed installer found/);
});

test("help prints usage and exits cleanly", () => {
  const result = run(["--help"]);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /--require-all/);
});
