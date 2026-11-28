#!/usr/bin/env node
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

const args = parseArgs(process.argv.slice(2));

if (args.help) {
  console.log(
    "usage: node scripts/updater-manifest.mjs --bundle-dir <dir> --base-url <url> [--version <x.y.z>] [--notes <file>] [--target <target>] [--out <file>]",
  );
  process.exit(0);
}

const bundleDir = args["bundle-dir"] || "src-tauri/target/release/bundle";
const baseUrl = (args["base-url"] || process.env.NOXGLOW_UPDATER_BASE_URL || "").replace(/\/+$/, "");
const target = args.target || "windows-x86_64";
const out = args.out || join(bundleDir, "latest.json");

if (!baseUrl) {
  fail("missing --base-url or NOXGLOW_UPDATER_BASE_URL");
}

const version = args.version || readVersion() || fail("missing --version and no version in tauri.conf.json");
const notes = args.notes
  ? readFileSync(resolve(args.notes), "utf8").trim()
  : process.env.NOXGLOW_UPDATER_NOTES || "";
const installer = newestInstaller(bundleDir);
const signature = readSignature(installer);
const url = `${baseUrl}/${encodeURIComponent(basename(installer))}`;

const manifest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  platforms: {
    [target]: {
      signature,
      url,
    },
  },
};

writeFileSync(out, `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`wrote ${out} for ${version} (${target}) from ${basename(installer)}`);

function parseArgs(argv) {
  const values = {};
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === "--help" || token === "-h") {
      values.help = true;
      continue;
    }
    if (!token.startsWith("--")) {
      fail(`unexpected argument ${token}`);
    }
    const name = token.slice(2);
    const value = argv[index + 1];
    if (!value || value.startsWith("--")) {
      fail(`missing value for --${name}`);
    }
    values[name] = value;
    index += 1;
  }
  return values;
}

function readVersion() {
  const configPath = resolve("src-tauri/tauri.conf.json");
  const config = JSON.parse(readFileSync(configPath, "utf8"));
  return typeof config.version === "string" && config.version.trim() ? config.version.trim() : null;
}

function newestInstaller(dir) {
  const folders = ["nsis", "msi"];
  const found = [];
  for (const folder of folders) {
    const path = join(dir, folder);
    let entries = [];
    try {
      entries = readdirSync(path);
    } catch {
      continue;
    }
    for (const entry of entries) {
      if (!/\.(exe|msi)$/i.test(entry)) continue;
      const file = join(path, entry);
      found.push({ file, modified: statSync(file).mtimeMs });
    }
  }
  if (!found.length) {
    fail(`no installer found under ${dir}/nsis or ${dir}/msi`);
  }
  found.sort((left, right) => right.modified - left.modified);
  return found[0].file;
}

function readSignature(installer) {
  const candidates = [`${installer}.sig`, installer.replace(/\.(exe|msi)$/i, ".sig")];
  for (const candidate of candidates) {
    try {
      const value = readFileSync(candidate, "utf8").trim();
      if (value) return value;
    } catch {
      continue;
    }
  }
  fail(`signature not found next to ${basename(installer)}; build with TAURI_SIGNING_PRIVATE_KEY set`);
}

function fail(message) {
  console.error(`updater-manifest: ${message}`);
  process.exit(1);
}
