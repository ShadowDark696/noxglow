#!/usr/bin/env node
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

const TARGETS = [
  ["windows-x86_64", "-setup.exe"],
  ["darwin-aarch64", ".app.tar.gz"],
  ["linux-x86_64", ".AppImage"],
];

const args = parseArgs(process.argv.slice(2));

if (args.help) {
  process.stdout.write(
    "usage: node scripts/updater-manifest.mjs --bundle-dir <dir> --base-url <url> [--version <x.y.z>] [--notes <file>] [--target <target>] [--require-all] [--out <file>]\n",
  );
  process.exit(0);
}

const bundleDir = args["bundle-dir"] || "src-tauri/target/release/bundle";
const baseUrl = (args["base-url"] || process.env.NOXGLOW_UPDATER_BASE_URL || "").replace(/\/+$/, "");
const out = args.out || join(bundleDir, "latest.json");

if (!baseUrl) {
  fail("missing --base-url or NOXGLOW_UPDATER_BASE_URL");
}

const version = args.version || readVersion() || fail("missing --version and no version in tauri.conf.json");
const notes = args.notes
  ? readFileSync(resolve(args.notes), "utf8").trim()
  : process.env.NOXGLOW_UPDATER_NOTES || "";
const platforms = collectInstalls(bundleDir, args.target);

if (!Object.keys(platforms).length) {
  fail(`no signed installer found under ${bundleDir}`);
}

if (args["require-all"]) {
  const missing = TARGETS.map(([target]) => target).filter(
    (target) => (!args.target || args.target === target) && !platforms[target],
  );
  if (missing.length) {
    fail(`missing signed installer for ${missing.join(", ")}`);
  }
}

const manifest = {
  version: version.replace(/^v/, ""),
  notes,
  pub_date: new Date().toISOString().replace(/\.\d{3}Z$/, "Z"),
  platforms: Object.fromEntries(
    Object.entries(platforms).map(([target, entry]) => [
      target,
      { signature: entry.signature, url: `${baseUrl}/${encodeURIComponent(entry.file)}` },
    ]),
  ),
};

writeFileSync(out, `${JSON.stringify(manifest, null, 2)}\n`);
process.stdout.write(`wrote ${out} for ${manifest.version} (${Object.keys(platforms).join(", ")})\n`);

function parseArgs(argv) {
  const values = {};
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === "--help" || token === "-h") {
      values.help = true;
      continue;
    }
    if (token === "--require-all") {
      values["require-all"] = true;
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

function listFiles(dir) {
  try {
    return readdirSync(dir)
      .map((entry) => join(dir, entry))
      .filter((path) => statSync(path).isFile());
  } catch {
    return [];
  }
}

function signatureFor(file) {
  for (const candidate of [`${file}.sig`, file.replace(/\.(exe|msi|AppImage)$/i, ".sig")]) {
    try {
      const value = readFileSync(candidate, "utf8").trim();
      if (value) return value;
    } catch {
      continue;
    }
  }
  return null;
}

function collectInstalls(dir, onlyTarget) {
  const files = [
    ...listFiles(dir),
    ...listFiles(join(dir, "nsis")),
    ...listFiles(join(dir, "msi")),
    ...listFiles(join(dir, "macos")),
    ...listFiles(join(dir, "appimage")),
  ];
  const found = {};
  for (const [target, suffix] of TARGETS) {
    if (onlyTarget && onlyTarget !== target) continue;
    const candidates = files
      .filter((file) => basename(file).endsWith(suffix) && !file.endsWith(".sig"))
      .sort((left, right) => statSync(right).mtimeMs - statSync(left).mtimeMs);
    for (const file of candidates) {
      const signature = signatureFor(file);
      if (!signature) continue;
      found[target] = { file: basename(file), signature };
      break;
    }
  }
  return found;
}

function fail(message) {
  process.stderr.write(`updater-manifest: ${message}\n`);
  process.exit(1);
}
