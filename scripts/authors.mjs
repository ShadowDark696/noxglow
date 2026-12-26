import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const MACHINE = /@anthropic\.com/i;
const WRITES = /\bgit\b[^\n;&|]*\b(commit|merge|rebase|cherry-pick|revert|am|pull)\b/;
const SENDS = /\bgit\b[^\n;&|]*\bpush\b|\bgh\s+pr\s+(create|merge)\b/;
const FORMAT = "%h %an <%ae> %cn <%ce> %(trailers:key=Co-Authored-By,valueonly,separator=%x2C)";

function git(...args) {
  return execFileSync("git", args, { encoding: "utf8" });
}

function signed(...range) {
  return git("log", `--format=${FORMAT}`, ...range)
    .split("\n")
    .filter((line) => MACHINE.test(line));
}

function refuse(reasons) {
  process.stderr.write(
    [
      "Commits in this repository belong to a person, not to a coding agent.",
      ...reasons,
      "Set git user.name and user.email to the person you work for, then redo the commits with --reset-author.",
      "",
    ].join("\n"),
  );
  process.exit(2);
}

function guard() {
  const command = JSON.parse(readFileSync(0, "utf8")).tool_input?.command ?? "";
  const sends = SENDS.test(command);
  if (!sends && !WRITES.test(command)) return;
  const reasons = ["GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"]
    .map((name) => `${name}: ${git("var", name).trim()}`)
    .filter((line) => MACHINE.test(line));
  if (MACHINE.test(command)) reasons.push("The command itself names an agent.");
  if (sends) reasons.push(...signed("HEAD", "--not", "--remotes"));
  if (reasons.length > 0) refuse(reasons);
}

const range = process.argv.slice(2);
if (range.length === 0) {
  guard();
} else {
  const found = signed(...range);
  if (found.length > 0) refuse(found);
}
