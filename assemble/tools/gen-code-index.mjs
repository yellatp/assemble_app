// Generates the committed code index under docs/index/. Deterministic: sorted output and no
// timestamps, so regenerating with the same HEAD is byte-for-byte identical and the staleness
// check can diff. No runtime dependencies beyond node: builtins and the `yaml` package already
// used by check-tracked.mjs / check-availability.mjs.
//
// Output files (each begins with a `_header` record):
//   files.jsonl     path, language, owning subsystem
//   symbols.jsonl   Rust `pub` items and TS exports with file:line
//   missions.json   pack.yaml + mission.yaml: id, pack, type, role, solution layout, tests
//   tests-map.json  source module -> covering test(s), only where derivable (marked INFERRED)
//   commands.json   the Tauri command surface (name, file:line)
//   deps.json       Rust crate and TS package dependency edges
//
// Every entry carries `status` = VERIFIED (traced to a file) or INFERRED (heuristic).
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { parse as parseYaml } from "yaml";

export const VERSION = "1";
const REPO_ROOT = resolve(import.meta.dirname, "../..");

export function loadConfig() {
  return JSON.parse(readFileSync(join(import.meta.dirname, "code-index.config.json"), "utf8"));
}

const CONFIG = loadConfig();
// Forward slash on purpose: `git ls-files` returns forward-slash paths, so this must match them
// exactly for `isNoise` to exclude the output directory on Windows.
const OUT_SUBDIR = CONFIG.outDir;
const GENERATION_COMMAND = CONFIG.generationCommand;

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

// Locale-independent string compare (UTF-16 code units). `localeCompare` and
// `localeCompare(b)` can reorder on a non-default locale, breaking byte-for-byte
// determinism across machines — never use them here.
const cmpStrings = (a, b) => (a < b ? -1 : a > b ? 1 : 0);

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

const IMAGE_EXT = new Set(CONFIG.ignore.imageExtensions);
const SKIP_SUFFIX = new Set(CONFIG.ignore.skipSuffixes);
const LOCKFILES = CONFIG.ignore.lockfiles;
const LANGUAGE_BY_EXT = CONFIG.languageByExtension;

function languageOf(path) {
  const ext = path.slice(path.lastIndexOf("."));
  return LANGUAGE_BY_EXT[ext] ?? "other";
}

function subsystemOf(path) {
  for (const { prefix, name } of CONFIG.subsystems) {
    if (path === prefix || path.startsWith(prefix + "/")) return name;
  }
  return "root";
}

function isNoise(path) {
  if (path === OUT_SUBDIR || path.startsWith(OUT_SUBDIR + "/")) return true;
  const ext = path.slice(path.lastIndexOf("."));
  if (IMAGE_EXT.has(ext)) return true;
  if (SKIP_SUFFIX.has(ext)) return true;
  for (const lock of LOCKFILES) if (path.endsWith(lock)) return true;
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
          file: CONFIG.tauriCommandsFile,
          line: j + 1,
          status: "VERIFIED",
        });
        break;
      }
    }
  }
  return commands.sort((a, b) => cmpStrings(a.name, b.name));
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
  const solutionPrefix = (
    relative(REPO_ROOT, missionDir) +
    "/" +
    CONFIG.missionLayout.solutionDir +
    "/"
  ).replaceAll("\\", "/");
  let hasNested = false;
  let hasPy = false;
  for (const file of filesSet) {
    if (!file.startsWith(solutionPrefix)) continue;
    if (!file.endsWith(".py")) continue;
    hasPy = true;
    if (file.slice(solutionPrefix.length).startsWith(CONFIG.missionLayout.nestedPrefix + "/"))
      hasNested = true;
  }
  if (!hasPy) return "none";
  return hasNested ? "nested" : "flat";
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

  packs.sort((a, b) => cmpStrings(String(a.id), String(b.id)));
  missions.sort((a, b) => cmpStrings(String(a.id), String(b.id)));
  return { packs, missions };
}

// ---------------------------------------------------------------------------
// Tests map (heuristic; INFERRED)
// ---------------------------------------------------------------------------

function collectTestsMap(files) {
  const edges = new Map(); // source -> Map(test -> basis)
  const add = (source, test, basis) => {
    if (!edges.has(source)) edges.set(source, new Map());
    const m = edges.get(source);
    if (!m.has(test)) m.set(test, basis);
  };

  // Resolve `assemble_core::<path>` to the longest existing source file (single-file module or
  // directory module), so `packs::install::install_bundled_packs` maps to `packs/install.rs`.
  const resolveRust = (modPath) => {
    const segs = modPath.split("::");
    for (let i = segs.length; i >= 1; i--) {
      const p = segs.slice(0, i).join("/");
      const asFile = `${CONFIG.rust.srcDir}/${p}.rs`;
      const asDir = `${CONFIG.rust.srcDir}/${p}/mod.rs`;
      if (files.includes(asFile)) return asFile;
      if (files.includes(asDir)) return asDir;
    }
    return null;
  };

  // Rust integration tests: naming + import.
  for (const file of files) {
    if (!file.startsWith(CONFIG.rust.testsDir + "/") || !file.endsWith(".rs")) continue;
    const name = file.split("/").pop().replace(/\.rs$/, "");
    const named = resolveRust(name);
    if (named) add(named, file, "naming");
    const content = readFileSync(join(REPO_ROOT, file), "utf8");
    const importRe = new RegExp(
      CONFIG.rust.cratePrefix + "::([a-z_][a-z0-9_]*(?:::[a-z_][a-z0-9_]*)*)",
      "g",
    );
    for (const m of content.matchAll(importRe)) {
      const src = resolveRust(m[1]);
      if (src) add(src, file, "import");
    }
  }

  // TypeScript tests: relative import + naming.
  for (const file of files) {
    if (!/\.test\.(ts|tsx)$/.test(file)) continue;
    const dir = dirname(file);
    const content = readFileSync(join(REPO_ROOT, file), "utf8");
    for (const m of content.matchAll(/from\s+["'](\.[^"']*)["']/g)) {
      const abs = join(dir, m[1]);
      for (const ext of ["", ".ts", ".tsx", "/index.ts", "/index.tsx"]) {
        const cand = (abs + ext).replaceAll("\\", "/");
        if (files.includes(cand)) {
          add(cand, file, "import");
          break;
        }
      }
    }
    const base = file.replace(/\.test\.(ts|tsx)$/, "").replace(/\/tests\//, "/src/");
    for (const ext of [".ts", ".tsx"]) {
      if (files.includes(base + ext)) add(base + ext, file, "naming");
    }
  }

  // Explicit: the e2e smoke suite spawns pack-cli (no source import to follow).
  if (files.includes("assemble/tests/e2e/smoke.test.ts")) {
    add(
      "assemble/tools/pack-cli/src/main.ts",
      "assemble/tests/e2e/smoke.test.ts",
      "spawns-pack-cli",
    );
  }

  // Source modules with inline `#[test]` unit tests (not integration tests).
  const inlineTests = files
    .filter((f) => f.startsWith(CONFIG.rust.srcDir + "/") && f.endsWith(".rs"))
    .filter((f) => readFileSync(join(REPO_ROOT, f), "utf8").includes("#[test]"))
    .sort();

  // Source modules with no derivable test (top-level assemble-core modules only; lib.rs,
  // directory re-export mod.rs files, and inline-tested modules are not "untested").
  const src = CONFIG.rust.srcDir;
  const coreModules = files.filter((f) => {
    const rel = f.startsWith(src + "/") ? f.slice(src.length + 1) : null;
    if (!rel) return false;
    const parts = rel.split("/");
    if (parts.length === 2 && parts[1] === "mod.rs") return parts[0] !== "packs";
    if (parts.length === 1 && rel.endsWith(".rs")) return rel !== "lib.rs";
    return false;
  });
  const noDerivable = coreModules.filter((m) => !edges.has(m) && !inlineTests.includes(m)).sort();

  return {
    edges: [...edges.entries()]
      .map(([source, tests]) => ({
        source,
        tests: [...tests.entries()]
          .map(([test, basis]) => ({ test, basis }))
          .sort((a, b) => cmpStrings(a.test, b.test)),
        status: "INFERRED",
      }))
      .sort((a, b) => cmpStrings(a.source, b.source)),
    inline_tests: inlineTests,
    no_derivable_test: noDerivable,
  };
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
  rust.sort((a, b) => cmpStrings(a.crate, b.crate));
  ts.sort((a, b) => cmpStrings(a.package, b.package));
  return { rust, ts };
}

// ---------------------------------------------------------------------------
// Generator entry
// ---------------------------------------------------------------------------

export function generateIndex(outDir = join(REPO_ROOT, OUT_SUBDIR)) {
  const files = trackedFiles().filter((f) => !isNoise(f));

  // files.jsonl
  const fileRows = files.map((path) => ({
    path,
    language: languageOf(path),
    subsystem: subsystemOf(path),
    status: "VERIFIED",
  }));

  // symbols.jsonl
  const symbolRows = [];
  for (const path of files) {
    if (path.endsWith(".rs")) {
      symbolRows.push(...rustSymbols(path, readFileSync(join(REPO_ROOT, path), "utf8")));
    } else if (path.endsWith(".ts") || path.endsWith(".tsx")) {
      symbolRows.push(...tsSymbols(path, readFileSync(join(REPO_ROOT, path), "utf8")));
    }
  }
  symbolRows.sort((a, b) => cmpStrings(a.path, b.path) || a.line - b.line);

  // missions.json
  const { packs, missions } = collectMissions(files);

  // tests-map.json
  const testsMap = collectTestsMap(files);

  // commands.json
  const commandsPath = CONFIG.tauriCommandsFile;
  const commands = files.includes(commandsPath)
    ? tauriCommands(readFileSync(join(REPO_ROOT, commandsPath), "utf8"))
    : [];

  // deps.json
  const deps = collectDeps(files);

  mkdirSync(outDir, { recursive: true });
  writeJsonl(outDir, "files.jsonl", fileRows);
  writeJsonl(outDir, "symbols.jsonl", symbolRows);
  writeJson(outDir, "missions.json", { packs, missions });
  writeJson(outDir, "tests-map.json", testsMap);
  writeJson(outDir, "commands.json", { commands });
  writeJson(outDir, "deps.json", { rust: deps.rust, ts: deps.ts });

  return {
    outDir,
    commit: commitHash(),
    files: fileRows.length,
    symbols: symbolRows.length,
    packs: packs.length,
    missions: missions.length,
    testsMap: testsMap.edges.length,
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
