// Fails when a mission or pack references a file that git does not track.
// This catches the case where a file exists in a developer's working tree but is
// gitignored (or simply never added), so a clean clone would fail validation.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { parse } from "yaml";

const repoRoot = resolve(import.meta.dirname, "../..");
const scanRoots = [join(repoRoot, "assemble-packs"), join(repoRoot, "assemble", "starter-pack")];

function walk(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) walk(full, out);
    else out.push(full);
  }
  return out;
}

function tracked(repoRelative) {
  const path = repoRelative.split(sep).join("/");
  try {
    const out = execFileSync("git", ["ls-files", "--", path], { cwd: repoRoot, encoding: "utf8" });
    return out.trim().length > 0;
  } catch {
    return false;
  }
}

const problems = [];
const seen = new Set();

function checkFile(baseDir, ref) {
  if (!ref || typeof ref !== "string") return;
  const abs = resolve(baseDir, ref);
  const rel = relative(repoRoot, abs);
  if (rel.startsWith("..")) return;
  if (seen.has(rel)) return;
  seen.add(rel);
  if (!tracked(rel)) {
    problems.push(`untracked file referenced: ${rel}`);
  }
}

function checkDir(baseDir, ref) {
  if (!ref || typeof ref !== "string") return;
  const abs = resolve(baseDir, ref);
  for (const file of walk(abs)) {
    checkFile(baseDir, relative(baseDir, file));
  }
}

function readYaml(file) {
  try {
    return parse(readFileSync(file, "utf8"));
  } catch (error) {
    problems.push(`cannot parse ${relative(repoRoot, file)}: ${error.message}`);
    return null;
  }
}

function checkMission(dir, file) {
  const mission = readYaml(file);
  if (!mission) return;
  const base = dir;
  checkFile(base, mission.brief);
  checkFile(base, mission.reference_answer);
  checkFile(base, mission.hints);
  for (const evidence of mission.evidence ?? []) checkFile(base, evidence);
  for (const request of mission.evidence_on_request ?? []) checkFile(base, request.file);
  for (const test of mission.build?.tests ?? []) checkFile(base, test.file);
  for (const data of mission.build?.data ?? []) checkFile(base, data.file);
  for (const scenario of mission.sector_scenarios ?? []) checkFile(base, scenario.brief);
  checkDir(base, mission.build?.starter);
  checkDir(base, mission.build?.solution);
}

function checkPack(dir, file) {
  const pack = readYaml(file);
  if (!pack) return;
  checkFile(dir, pack.diagnostic);
  for (const dataset of pack.datasets ?? []) checkFile(dir, dataset);
}

for (const root of scanRoots) {
  for (const file of walk(root)) {
    if (basename(file) === "mission.yaml") checkMission(dirname(file), file);
    if (basename(file) === "pack.yaml") checkPack(dirname(file), file);
  }
}

if (problems.length > 0) {
  for (const problem of problems) console.error(problem);
  console.error(`check-tracked: ${problems.length} referenced file(s) are not tracked by git`);
  process.exit(1);
}
console.log("check-tracked: all referenced files are tracked");
