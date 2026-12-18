// Validates the committed code index (docs/index/) and the docs that cite it.
//
// 1. Staleness: regenerates to a temp dir and diffs against the committed index,
//    ignoring only the self-referential `_header.commit` value.
// 2. Cited paths: every file-path token in AGENTS.md (3 levels) and docs/STATUS.md
//    must be a git-tracked file (so a fresh clone + CI agree).
// 3. Coverage: every directory holding a pack.yaml or mission.yaml appears in missions.json.
// 4. Mission files: every authored mission (assemble-packs/ + starter-pack/) has the
//    files its mission.yaml references; discrepancies are flagged, not fixed.
//
// No runtime dependencies beyond node builtins + the same `yaml` package used by
// check-tracked.mjs.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { tmpdir } from "node:os";
import { parse as parseYaml } from "yaml";
import { generateIndex, loadConfig } from "./gen-code-index.mjs";

const REPO_ROOT = resolve(import.meta.dirname, "../..");
const CONFIG = loadConfig();
const INDEX_DIR = join(REPO_ROOT, CONFIG.outDir);
const problems = [];

function git(args) {
  return execFileSync("git", args, {
    cwd: REPO_ROOT,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
}

function trackedFiles() {
  return git(["ls-files"]).trim().split("\n").filter(Boolean).sort();
}

function isTracked(relPath) {
  const path = relPath.split(sep).join("/");
  try {
    return git(["ls-files", "--", path]).trim().length > 0;
  } catch {
    return false;
  }
}

// ---------------------------------------------------------------------------
// 1. Staleness
// ---------------------------------------------------------------------------

function normalizeCommit(text) {
  return text
    .replace(/\r\n/g, "\n") // line-ending-insensitive: autocrlf can CRLF-ify the committed index on checkout
    .replace(/"commit"\s*:\s*"[0-9a-f]{40}"/g, '"commit": "<base>"');
}

function checkStaleness() {
  const tmp = join(tmpdir(), "assemble-index-check");
  rmSync(tmp, { recursive: true, force: true });
  generateIndex(tmp);

  const expected = readdirSync(INDEX_DIR)
    .filter((f) => f.endsWith(".json") || f.endsWith(".jsonl"))
    .sort();
  const actual = readdirSync(tmp).sort();

  for (const name of expected) {
    if (!actual.includes(name)) problems.push(`index: ${name} is committed but not regenerated`);
  }
  for (const name of actual) {
    if (!expected.includes(name)) problems.push(`index: ${name} is regenerated but not committed`);
  }
  for (const name of expected) {
    if (!actual.includes(name)) continue;
    const committed = normalizeCommit(readFileSync(join(INDEX_DIR, name), "utf8"));
    const fresh = normalizeCommit(readFileSync(join(tmp, name), "utf8"));
    if (committed !== fresh) {
      problems.push(`index: ${name} is stale — run \`npm run docs:index\``);
    }
  }
  rmSync(tmp, { recursive: true, force: true });
}

// ---------------------------------------------------------------------------
// 2. Cited paths
// ---------------------------------------------------------------------------

const ROUTER_FILES = CONFIG.routerFiles;

const EXT = /\.(md|yaml|yml|rs|ts|tsx|mjs|js|json|jsonl|toml|sql|csv|py|css|sh|ps1|txt)$/;

function citedPathTokens(content) {
  const tokens = [];
  for (const m of content.matchAll(/`([^`]+)`/g)) tokens.push(m[1]);
  return tokens.filter((tok) => {
    if (/[\s{}*<>$%()@]/.test(tok)) return false;
    if (!tok.includes("/")) return false;
    if (!EXT.test(tok)) return false;
    return true;
  });
}

function checkCitedPaths() {
  for (const rel of ROUTER_FILES) {
    const abs = join(REPO_ROOT, rel);
    if (!existsSync(abs)) {
      problems.push(`cited-paths: ${rel} does not exist`);
      continue;
    }
    const base = dirname(abs);
    const seen = new Set();
    for (const tok of citedPathTokens(readFileSync(abs, "utf8"))) {
      if (seen.has(tok)) continue;
      seen.add(tok);
      const candidates = [relative(REPO_ROOT, resolve(base, tok)), tok];
      const ok = candidates.some((c) => !c.startsWith("..") && isTracked(c));
      if (!ok) problems.push(`cited-paths: ${rel} cites untracked/missing file \`${tok}\``);
    }
  }
}

// ---------------------------------------------------------------------------
// 3. Coverage: every pack.yaml / mission.yaml directory is in missions.json
// ---------------------------------------------------------------------------

function indexPaths() {
  const data = JSON.parse(readFileSync(join(INDEX_DIR, "missions.json"), "utf8"));
  const set = new Set();
  for (const p of data.packs ?? []) set.add(p.path);
  for (const m of data.missions ?? []) set.add(m.path);
  return set;
}

function checkCoverage() {
  const indexed = indexPaths();
  const manifests = trackedFiles().filter(
    (f) => f.endsWith("/pack.yaml") || f.endsWith("/mission.yaml"),
  );
  for (const file of manifests) {
    if (!indexed.has(file))
      problems.push(`coverage: ${file} is missing from docs/index/missions.json`);
  }
}

// ---------------------------------------------------------------------------
// 4. Mission required files (authored content only; fixtures are intentionally
//    broken and are excluded)
// ---------------------------------------------------------------------------

function readYaml(file) {
  try {
    return parseYaml(readFileSync(file, "utf8"));
  } catch (error) {
    problems.push(`mission-files: cannot parse ${relative(REPO_ROOT, file)}: ${error.message}`);
    return null;
  }
}

function checkMissionFiles() {
  const missions = trackedFiles().filter(
    (f) =>
      f.endsWith("/mission.yaml") &&
      CONFIG.missionScopes.some((s) => f.startsWith(s + "/") || f === s),
  );
  for (const rel of missions) {
    const abs = join(REPO_ROOT, rel);
    const mission = readYaml(abs);
    if (!mission) continue;
    const base = dirname(abs);
    const refs = [];
    if (mission.brief) refs.push(mission.brief);
    if (mission.reference_answer) refs.push(mission.reference_answer);
    if (mission.hints) refs.push(mission.hints);
    for (const e of mission.evidence ?? []) if (typeof e === "string") refs.push(e);
    for (const r of mission.evidence_on_request ?? []) if (r?.file) refs.push(r.file);
    for (const t of mission.build?.tests ?? []) if (t?.file) refs.push(t.file);
    for (const d of mission.build?.data ?? []) if (d?.file) refs.push(d.file);
    for (const s of mission.sector_scenarios ?? []) if (s?.brief) refs.push(s.brief);
    for (const ref of refs) {
      if (!existsSync(resolve(base, ref))) {
        problems.push(`mission-files: ${rel} references missing ${ref}`);
      }
    }
    for (const dirRef of [mission.build?.starter, mission.build?.solution]) {
      if (typeof dirRef === "string" && !existsSync(resolve(base, dirRef))) {
        problems.push(`mission-files: ${rel} references missing directory ${dirRef}`);
      }
    }
  }
}

// ---------------------------------------------------------------------------
// 5. Skill: cited paths resolve + index queries return results
// ---------------------------------------------------------------------------

const SKILLS_DIR = join(REPO_ROOT, ".agents", "skills");

function checkSkills() {
  if (!existsSync(SKILLS_DIR)) return;
  for (const dir of readdirSync(SKILLS_DIR)) {
    const skill = join(SKILLS_DIR, dir, "SKILL.md");
    if (!existsSync(skill)) continue;
    const rel = relative(REPO_ROOT, skill).split(sep).join("/");
    const content = readFileSync(skill, "utf8");
    const base = dirname(skill);

    const seen = new Set();
    for (const tok of citedPathTokens(content)) {
      if (seen.has(tok)) continue;
      seen.add(tok);
      const candidates = [relative(REPO_ROOT, resolve(base, tok)), tok];
      if (!candidates.some((c) => !c.startsWith("..") && isTracked(c))) {
        problems.push(`skill: ${rel} cites untracked/missing file \`${tok}\``);
      }
    }

    for (const m of content.matchAll(/rg\s+'([^']+)'\s+(docs\/index\/[A-Za-z0-9_.-]+)/g)) {
      const pattern = m[1];
      const file = m[2];
      const target = join(REPO_ROOT, file);
      if (!existsSync(target) || !readFileSync(target, "utf8").includes(pattern)) {
        problems.push(`skill: ${rel} query \`rg '${pattern}' ${file}\` returns no results`);
      }
    }
  }
}

// ---------------------------------------------------------------------------

checkStaleness();
checkCitedPaths();
checkCoverage();
checkMissionFiles();
checkSkills();

if (problems.length > 0) {
  for (const problem of problems) console.error(problem);
  console.error(`check-code-index: ${problems.length} problem(s)`);
  process.exit(1);
}
console.log(
  "check-code-index: index fresh, cited paths resolve, coverage complete, mission files present, skill valid",
);
