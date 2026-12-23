#!/usr/bin/env node
import { spawn, spawnSync } from "node:child_process";
import { createReadStream, existsSync, openSync, readFileSync, readdirSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { basename, join } from "node:path";

const PORT = 47990;
const UPDATE_LIMIT_MS = 300_000;
const SETTLED_MS = 45_000;
const [oldDir, newDir] = process.argv.slice(2);
const exe = join(process.env.LOCALAPPDATA, "Noxglow", "noxglow.exe");
const attempt = join(process.env.APPDATA, "app.noxglow.desktop", "update-attempt.json");

function say(message) {
  process.stdout.write(`${message}\n`);
}

function fail(message) {
  say(`FAIL ${message}`);
  process.exit(1);
}

function shell(command) {
  const result = spawnSync("powershell", ["-NoProfile", "-Command", command], { encoding: "utf8" });
  return (result.stdout ?? "").trim();
}

function installedVersion() {
  return existsSync(exe) ? shell(`(Get-Item '${exe}').VersionInfo.ProductVersion`) : "";
}

function running() {
  return shell("(Get-Process noxglow -ErrorAction SilentlyContinue).Id -join ' '").split(" ").filter(Boolean);
}

function alive() {
  return shell(
    "Get-CimInstance Win32_Process | Where-Object Name -match 'noxglow|setup' | ForEach-Object { '{0}:{1}' -f $_.Name, $_.ProcessId }",
  )
    .split(/\r?\n/)
    .filter(Boolean)
    .sort()
    .join(" ");
}

function findSetup(folder) {
  const name = readdirSync(folder, { recursive: true }).find((entry) => String(entry).endsWith("-setup.exe"));
  return name ? join(folder, String(name)) : fail(`no setup in ${folder}`);
}

function versionOf(setup) {
  return basename(setup).split("_")[1];
}

function serve(setup) {
  const base = `http://127.0.0.1:${PORT}`;
  const release = {
    tag_name: `v${versionOf(setup)}`,
    body: "rehearsal",
    published_at: new Date().toISOString(),
    assets: [
      { name: basename(setup), url: `${base}/setup` },
      { name: `${basename(setup)}.sig`, url: `${base}/signature` },
    ],
  };
  const server = createServer((request, response) => {
    say(`served ${request.url}`);
    if (request.url === "/setup") {
      response.writeHead(200, { "content-length": statSync(setup).size });
      createReadStream(setup).pipe(response);
      return;
    }
    if (request.url === "/signature") {
      response.end(readFileSync(`${setup}.sig`, "utf8"));
      return;
    }
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify(release));
  });
  server.listen(PORT, "127.0.0.1");
  return { NOXGLOW_UPDATE_API: base, NOXGLOW_UPDATE_TOKEN: "rehearsal" };
}

const pause = (ms) => new Promise((done) => setTimeout(done, ms));

const oldSetup = findSetup(oldDir);
spawnSync(oldSetup, ["/S"], { stdio: "inherit" });
const before = installedVersion();
say(`installed ${before || "nothing"}`);
if (before !== versionOf(oldSetup)) fail(`expected ${versionOf(oldSetup)}`);

const extra = newDir ? serve(findSetup(newDir)) : {};
const log = openSync("app.log", "a");
const app = spawn(exe, [], {
  detached: true,
  stdio: ["ignore", log, log],
  env: { ...process.env, ...extra, RUST_LOG: "info" },
});
app.unref();
const started = Date.now();
let after = before;
let seen = "";
while (Date.now() - started < UPDATE_LIMIT_MS) {
  await pause(1000);
  after = installedVersion();
  const now = `${after || "no exe"} | ${alive() || "nothing running"}`;
  if (now !== seen) say(`+${Math.round((Date.now() - started) / 1000)}s ${now}`);
  seen = now;
  const pids = running();
  if (after && after !== before && pids.length && !pids.includes(String(app.pid))) break;
}
const seconds = Math.round((Date.now() - started) / 1000);
say(`version ${before} -> ${after} after ${seconds}s, processes ${running().join(" ")}`);
say(existsSync(attempt) ? readFileSync(attempt, "utf8") : "no attempt file");
if (after === before) fail("the app did not update itself");
if (newDir && after !== versionOf(findSetup(newDir))) fail("unexpected version");

const reopened = running();
if (!reopened.length) fail("the app did not come back");
await pause(SETTLED_MS);
if (running().join(" ") !== reopened.join(" ")) fail(`the app restarted again: ${running().join(" ")}`);
say("OK updated once and stayed open");
process.exit(0);
