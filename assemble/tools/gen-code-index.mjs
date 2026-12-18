// Generates the committed code index under docs/index/. Deterministic: sorted output and no
// timestamps, so regenerating with the same HEAD is byte-for-byte identical and the staleness
// check can diff. No runtime dependencies beyond node: builtins and the `yaml` package already
// used by check-tracked.mjs / check-availability.mjs.
//
// Output files (each begins with a `_header` record):
//   files.jsonl     path, language, size, owning subsystem
//   symbols.jsonl   Rust `pub` items and TS exports with file:line
//   missions.json   pack.yaml + mission.yaml: id, pack, type, role, solution layout, tests
//   tests-map.json  source module -> covering test(s), only where derivable (marked INFERRED)
//   commands.json   the Tauri command surface (name, file:line)
//   deps.json       Rust crate and TS package dependency edges
//
// Every entry carries `status` = VERIFIED (traced to a file) or INFERRED (heuristic).
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { parse as parseYaml } from "yaml";

export const VERSION = "1";
const REPO_ROOT = resolve(import.meta.dirname, "../..");
// Forward slash on purpose: `git ls-files` returns forward-slash paths, so this must match them
// exactly for `isNoise` to exclude the output directory on Windows.
const OUT_SUBDIR = "docs/index";

const GENERATION_COMMAND = "node tools/gen-code-index.mjs";

// ---------------------------------------------------------------------------
// Determinism helpers
// ---------------------------------------------------------------------------

function git(args) {
  return execFileSync("git", args, {
    cwd: REPO_ROOT,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
}

function commitHash() {
  return git(["rev-parse", "HEAD"]).trim();
}

function header() {
  return {
    commit: commitHash(),
    generator: "gen-code-index.mjs",
    version: VERSION,
    command: GENERATION_COMMAND,
  };
}

function writeJsonl(outDir, name, rows) {
  const lines = [JSON.stringify({ _header: header() })];
  for (const row of rows) lines.push(JSON.stringify(row));
  writeFileSync(join(outDir, name), lines.join("\n") + "\n");
}

function writeJson(outDir, name, obj) {
  writeFileSync(join(outDir, name), JSON.stringify({ _header: header(), ...obj }, null, 2) + "\n");
}

// ---------------------------------------------------------------------------
// File classification
// ---------------------------------------------------------------------------

const IMAGE_EXT = new Set([".png", ".ico", ".icns", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"]);
const SKIP_SUFFIX = new Set([".log", ".zip", ".db", ".sqlite", ".sqlite3", ".tsbuildinfo"]);

const LANGUAGE_BY_EXT = {
  ".rs": "Rust",
  ".ts": "TypeScript",
  ".tsx": "TypeScript",
  ".mjs": "JavaScript",
  ".js": "JavaScript",
  ".py": "Python",
  ".yaml": "YAML",
  ".yml": "YAML",
  ".json": "JSON",
  ".jsonl": "JSON Lines",
  ".md": "Markdown",
  ".sql": "SQL",
  ".csv": "CSV",
  ".toml": "TOML",
  ".css": "CSS",
  ".ps1": "PowerShell",
  ".sh": "Shell",
  ".xml": "XML",
};

function languageOf(path) {
  const ext = path.slice(path.lastIndexOf("."));
  return LANGUAGE_BY_EXT[ext] ?? "other";
}

function subsystemOf(path) {
  const prefixes = [
    ["assemble/app/src-tauri", "app (tauri)"],
    ["assemble/app", "app"],
    ["assemble/crates/assemble-core", "assemble-core"],
    ["assemble/packages/core-ui", "core-ui"],
    ["assemble/packages/runners", "runners"],
    ["assemble/packages/schemas", "schemas"],
    ["assemble/tools/pack-cli", "pack-cli"],
    ["assemble/tools", "tools"],
    ["assemble/starter-pack", "starter-pack"],
    ["assemble/tests", "e2e"],
    ["assemble/docs", "docs (app)"],
    ["assemble-packs", "content packs"],
    [".github", "ci"],
    ["docs", "docs (workspace)"],
  ];
  for (const [prefix, name] of prefixes) {
    if (path === prefix || path.startsWith(prefix + "/")) return name;
  }
  return "root";
}

function isNoise(path) {
  if (path === OUT_SUBDIR || path.startsWith(OUT_SUBDIR + "/")) return true;
  const ext = path.slice(path.lastIndexOf("."));
  if (IMAGE_EXT.has(ext)) return true;
  if (SKIP_SUFFIX.has(ext)) return true;
  if (path.endsWith("Cargo.lock") || path.endsWith("package-lock.json")) return true;
  return false;
}

function trackedFiles() {
  return git(["ls-files"]).trim().split("\n").filter(Boolean).sort();
}

// ---------------------------------------------------------------------------
// Symbol extraction
// ---------------------------------------------------------------------------

const RUST_ITEM =
  /^\s*pub(\s*\([^)]*\))?\s+(async\s+)?(fn|struct|enum|trait|mod|const|static|type|use)\s+([A-Za-z_][A-Za-z0-9_:]*)/;
const TS_EXPORT =
  /^\s*export\s+(default\s+)?(async\s+)?(function|const|let|var|class|interface|type|enum|abstract\s+class)\s+([A-Za-z_$][A-Za-z0-9_$]*)/;

function rustSymbols(path, content) {
  const out = [];
  const lines = content.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const m = lines[i].match(RUST_ITEM);
    if (!m) continue;
    out.push({
      path,
      line: i + 1,
      language: "Rust",
      kind: m[3],
      name: m[4],
      status: "VERIFIED",
    });
  }
  return out;
}

function tsSymbols(path, content) {
  const out = [];
  const lines = content.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const m = lines[i].match(TS_EXPORT);
    if (!m) continue;
    out.push({
      path,
      line: i + 1,
      language: "TypeScript",
      kind: m[3].replace("abstract ", "abstract ").trim(),
      name: m[4],
      status: "VERIFIED",
    });
  }
  return out;
}

// ---------------------------------------------------------------------------
// Tauri command surface
// ---------------------------------------------------------------------------

function tauriCommands(content) {
  const commands = [];
  const lines = content.split("\n");
  for (let i = 0; i < lines.length; i++) {
    if (!lines[i].includes("#[tauri::command]")) continue;
    for (let j = i + 1; j < Math.min(i + 6, lines.length); j++) {
      const m = lines[j].match(/^\s*pub\s+fn\s+([A-Za-z_][A-Za-z0-9_]*)/);
      if (m) {
        commands.push({
          name: m[1],
          file: "assemble/app/src-tauri/src/commands.rs",
          line: j + 1,
          status: "VERIFIED",
        });
        break;
      }
    }
  }
  return commands.sort((a, b) => a.name.localeCompare(b.name));
}

// ---------------------------------------------------------------------------
// Missions and packs
// ---------------------------------------------------------------------------

function walkUpPack(dir) {
  let current = dir;
  while (true) {
    const candidate = join(current, "pack.yaml");
    if (existsSync(candidate)) return candidate;
    const parent = dirname(current);
    if (parent === current || parent === REPO_ROOT) return null;
    current = parent;
  }
}

function readYaml(path) {
  try {
    return parseYaml(readFileSync(path, "utf8"));
  } catch {
    return null;
  }
}

function solutionLayout(missionDir, filesSet) {
  const solutionPrefix = (relative(REPO_ROOT, missionDir) + "/solution/").replaceAll("\\", "/");
  let hasSrc = false;
  let hasPy = false;
  for (const file of filesSet) {
    if (!file.startsWith(solutionPrefix)) continue;
    if (!file.endsWith(".py")) continue;
    hasPy = true;
    if (file.slice(solutionPrefix.length).startsWith("src/")) hasSrc = true;
  }
  if (!hasPy) return "none";
  return hasSrc ? "nested" : "flat";
}

function collectMissions(files) {
  const filesSet = new Set(files);
  const packs = [];
  const missions = [];
  const missionYaml = files.filter((f) => f.endsWith("/mission.yaml") || f === "mission.yaml");
  const packYaml = files.filter((f) => f.endsWith("/pack.yaml") || f === "pack.yaml");

  for (const file of packYaml) {
    const pack = readYaml(join(REPO_ROOT, file));
    if (!pack) continue;
    packs.push({
      id: pack.id ?? null,
      type: pack.type ?? null,
      version: pack.version ?? null,
      path: file,
      status: "VERIFIED",
    });
  }

  for (const file of missionYaml) {
    const missionDir = dirname(join(REPO_ROOT, file));
    const mission = readYaml(join(REPO_ROOT, file));
    if (!mission) continue;
    const packFile = walkUpPack(missionDir);
    let packId = null;
    let packType = null;
    if (packFile) {
      const pack = readYaml(packFile);
      packId = pack?.id ?? null;
      packType = pack?.type ?? null;
    }
    const testFiles = (mission.build?.tests ?? [])
      .map((t) => (typeof t.file === "string" ? t.file : null))
      .filter(Boolean);
    missions.push({
      id: mission.id ?? null,
      pack: packId,
      pack_type: packType,
      kind: mission.kind ?? null,
      simulation_type: mission.simulation_type ?? null,
      role: mission.specialization ?? null,
      experience_band: mission.experience_band ?? null,
      sequence: mission.sequence ?? null,
      solution_layout: solutionLayout(missionDir, filesSet),
      test_files: testFiles,
      path: file,
      status: "VERIFIED",
    });
  }

  packs.sort((a, b) => String(a.id).localeCompare(String(b.id)));
  missions.sort((a, b) => String(a.id).localeCompare(String(b.id)));
  return { packs, missions };
}

// ---------------------------------------------------------------------------
// Tests map (heuristic; INFERRED)
// ---------------------------------------------------------------------------

function collectTestsMap(files) {
  const edges = new Map(); // source -> Set(test)

  // Rust: scan assemble-core tests for `assemble_core::module` references.
  for (const file of files) {
    if (!file.startsWith("assemble/crates/assemble-core/tests/") || !file.endsWith(".rs")) continue;
    const content = readFileSync(join(REPO_ROOT, file), "utf8");
    for (const m of content.matchAll(/assemble_core::([a-z_][a-z0-9_]*)(::[a-z_][a-z0-9_]*)*/g)) {
      const modulePath = m[1] + (m[2] ?? "");
      const source = `assemble/crates/assemble-core/src/${modulePath.split("::").join("/")}.rs`;
      if (!files.includes(source) && !files.includes(source.replace(/\.rs$/, "/mod.rs"))) continue;
      const real = files.includes(source) ? source : source.replace(/\.rs$/, "/mod.rs");
      if (!edges.has(real)) edges.set(real, new Set());
      edges.get(real).add(file);
    }
  }

  // TypeScript: naming convention <src>/x.ts(x) -> <tests>/x.test.ts(x).
  for (const file of files) {
    if (!/\.test\.(ts|tsx)$/.test(file)) continue;
    const base = file.replace(/\.test\.(ts|tsx)$/, "");
    const srcCandidates = [".ts", ".tsx"].map((e) => base + e);
    for (const src of srcCandidates) {
      if (files.includes(src)) {
        if (!edges.has(src)) edges.set(src, new Set());
        edges.get(src).add(file);
      }
    }
  }

  return [...edges.entries()]
    .map(([source, tests]) => ({
      source,
      tests: [...tests].sort(),
      basis: "import-or-naming",
      status: "INFERRED",
    }))
    .sort((a, b) => a.source.localeCompare(b.source));
}

// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------

function tomlSectionDeps(content) {
  const deps = new Set();
  let section = null;
  for (const line of content.split("\n")) {
    const head = line.match(/^\s*\[([^\]]+)\]\s*$/);
    if (head) {
      section = head[1];
      continue;
    }
    if (
      section !== "dependencies" &&
      section !== "dev-dependencies" &&
      section !== "build-dependencies"
    )
      continue;
    const entry = line.match(/^\s*([A-Za-z0-9_-]+)\s*=/);
    if (entry) deps.add(entry[1]);
  }
  return deps;
}

function cargoName(content) {
  const m = content.match(/^\s*name\s*=\s*"([^"]+)"/m);
  return m ? m[1] : null;
}

function collectDeps(files) {
  const rust = [];
  const ts = [];
  for (const file of files) {
    if (file.endsWith("Cargo.toml")) {
      const content = readFileSync(join(REPO_ROOT, file), "utf8");
      const name = cargoName(content);
      if (!name) continue;
      rust.push({
        crate: name,
        manifest: file,
        depends_on: [...tomlSectionDeps(content)].sort(),
        status: "VERIFIED",
      });
    }
    if (file.endsWith("package.json")) {
      const content = readFileSync(join(REPO_ROOT, file), "utf8");
      let pkg;
      try {
        pkg = JSON.parse(content);
      } catch {
        continue;
      }
      if (!pkg.name) continue;
      ts.push({
        package: pkg.name,
        manifest: file,
        dependencies: Object.keys(pkg.dependencies ?? {}).sort(),
        devDependencies: Object.keys(pkg.devDependencies ?? {}).sort(),
        status: "VERIFIED",
      });
    }
  }
  rust.sort((a, b) => a.crate.localeCompare(b.crate));
  ts.sort((a, b) => a.package.localeCompare(b.package));
  return { rust, ts };
}

// ---------------------------------------------------------------------------
// Generator entry
// ---------------------------------------------------------------------------

export function generateIndex(outDir = join(REPO_ROOT, OUT_SUBDIR)) {
  const files = trackedFiles().filter((f) => !isNoise(f));

  // files.jsonl
  const fileRows = files.map((path) => {
    const abs = join(REPO_ROOT, path);
    return {
      path,
      language: languageOf(path),
      size: statSync(abs).size,
      subsystem: subsystemOf(path),
      status: "VERIFIED",
    };
  });

  // symbols.jsonl
  const symbolRows = [];
  for (const path of files) {
    if (path.endsWith(".rs")) {
      symbolRows.push(...rustSymbols(path, readFileSync(join(REPO_ROOT, path), "utf8")));
    } else if (path.endsWith(".ts") || path.endsWith(".tsx")) {
      symbolRows.push(...tsSymbols(path, readFileSync(join(REPO_ROOT, path), "utf8")));
    }
  }
  symbolRows.sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line);

  // missions.json
  const { packs, missions } = collectMissions(files);

  // tests-map.json
  const testsMap = collectTestsMap(files);

  // commands.json
  const commandsPath = "assemble/app/src-tauri/src/commands.rs";
  const commands = files.includes(commandsPath)
    ? tauriCommands(readFileSync(join(REPO_ROOT, commandsPath), "utf8"))
    : [];

  // deps.json
  const deps = collectDeps(files);

  mkdirSync(outDir, { recursive: true });
  writeJsonl(outDir, "files.jsonl", fileRows);
  writeJsonl(outDir, "symbols.jsonl", symbolRows);
  writeJson(outDir, "missions.json", { packs, missions });
  writeJson(outDir, "tests-map.json", { edges: testsMap });
  writeJson(outDir, "commands.json", { commands });
  writeJson(outDir, "deps.json", { rust: deps.rust, ts: deps.ts });

  return {
    outDir,
    commit: commitHash(),
    files: fileRows.length,
    symbols: symbolRows.length,
    packs: packs.length,
    missions: missions.length,
    testsMap: testsMap.length,
    commands: commands.length,
    rustDeps: deps.rust.length,
    tsDeps: deps.ts.length,
  };
}

// CLI entry (used by `npm run docs:index`)
import { pathToFileURL } from "node:url";
if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const outDir = process.argv[2] ? resolve(process.argv[2]) : join(REPO_ROOT, OUT_SUBDIR);
  const summary = generateIndex(outDir);
  console.log(`index written to ${relative(REPO_ROOT, outDir) || "."}`);
  console.log(
    `files=${summary.files} symbols=${summary.symbols} packs=${summary.packs} missions=${summary.missions} ` +
      `testsMap=${summary.testsMap} commands=${summary.commands} rustDeps=${summary.rustDeps} tsDeps=${summary.tsDeps}`,
  );
}
