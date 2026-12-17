import { readFileSync, readdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { loadPyodide } from "pyodide";
import {
  buildPythonProjectSource,
  parsePythonProjectResult,
  type PythonProjectDataFile,
} from "../../../packages/runners/src/python-project.ts";
import { diagnostic, type PackDiagnostic } from "./diagnostics.ts";
import { collectNamedFiles, readYamlFile, resolveSafePath } from "./fs-utils.ts";
import { validatePath } from "./validate.ts";

type MissionDoc = {
  build?: {
    runtime?: string;
    starter?: string;
    solution?: string;
    data?: Array<{ id?: string; file?: string }>;
    tests?: Array<{ id?: string; name?: string; file?: string; critical?: boolean }>;
  };
};

export async function verifyPath(target: string): Promise<PackDiagnostic[]> {
  const validation = validatePath(target, { published: false });
  if (validation.length > 0) return validation;

  const missionFiles = collectNamedFiles(target, "mission.yaml");
  const diagnostics: PackDiagnostic[] = [];
  for (const file of missionFiles) {
    const { value } = readYamlFile(file);
    if (!value || typeof value !== "object") continue;
    const mission = value as MissionDoc;
    const build = mission.build;
    if (!build || (build.runtime !== "python" && build.runtime !== "sql")) continue;
    diagnostics.push(...(await verifyPythonMission(build, file, dirname(file))));
  }
  return diagnostics;
}

async function verifyPythonMission(
  build: NonNullable<MissionDoc["build"]>,
  file: string,
  dir: string,
): Promise<PackDiagnostic[]> {
  const diagnostics: PackDiagnostic[] = [];
  const starterRef = build.starter;
  const solutionRef = build.solution;
  if (typeof starterRef !== "string" || typeof solutionRef !== "string") {
    diagnostics.push(
      diagnostic("VERIFY_FAILED", "Python mission requires starter and solution for verification", {
        file,
        path: "/build",
      }),
    );
    return diagnostics;
  }
  const starterDir = resolveSafe(dir, starterRef);
  const solutionDir = resolveSafe(dir, solutionRef);
  if (!starterDir || !solutionDir) {
    diagnostics.push(
      diagnostic("VERIFY_FAILED", "Invalid starter or solution path", { file, path: "/build" }),
    );
    return diagnostics;
  }

  const tests = Array.isArray(build.tests) ? build.tests : [];
  const testSources = tests.map((t) => {
    const testPath = typeof t.file === "string" ? resolveSafe(dir, t.file) : null;
    return {
      id: String(t.id),
      critical: Boolean(t.critical),
      source: testPath ? readFileSync(testPath, "utf8") : "",
      file: String(t.file),
    };
  });

  const starterFiles = readPythonDir(starterDir);
  const solutionFiles = readPythonDir(solutionDir);
  const dataFiles = readDataFiles(dir, Array.isArray(build.data) ? build.data : []);
  const pyodide = await loadPyodide();

  const starterRaw = await pyodide.runPythonAsync(
    buildPythonProjectSource(
      starterFiles,
      testSources.map((t) => ({ id: t.id, source: t.source })),
      dataFiles,
    ),
  );
  const starterResults = parsePythonProjectResult(String(starterRaw)).results;
  for (const test of testSources.filter((t) => t.critical)) {
    const result = starterResults.find((r) => r.id === test.id);
    if (!result || result.passed) {
      diagnostics.push(
        diagnostic("VERIFY_FAILED", `Starter passed critical test ${test.id}`, {
          file,
          path: `/build/tests`,
        }),
      );
    }
  }

  const solutionRaw = await pyodide.runPythonAsync(
    buildPythonProjectSource(
      solutionFiles,
      testSources.map((t) => ({ id: t.id, source: t.source })),
      dataFiles,
    ),
  );
  const solutionResults = parsePythonProjectResult(String(solutionRaw)).results;
  for (const test of testSources) {
    const result = solutionResults.find((r) => r.id === test.id);
    if (!result || !result.passed) {
      diagnostics.push(
        diagnostic(
          "VERIFY_FAILED",
          `Solution failed test ${test.id}: ${result?.output ?? "missing result"}`,
          { file, path: `/build/tests` },
        ),
      );
    }
  }

  return diagnostics;
}

function resolveSafe(dir: string, ref: string): string | null {
  const resolved = resolveSafePath(dir, ref, dir, "/");
  return typeof resolved === "string" ? resolved : null;
}

function readDataFiles(
  dir: string,
  specs: Array<{ id?: string; file?: string }>,
): PythonProjectDataFile[] {
  const out: PythonProjectDataFile[] = [];
  for (const spec of specs) {
    const id = String(spec.id ?? "");
    const fileRef = typeof spec.file === "string" ? spec.file : "";
    const resolved = fileRef ? resolveSafe(dir, fileRef) : null;
    if (!resolved) continue;
    const kind = resolved.endsWith(".csv") ? "csv" : resolved.endsWith(".sql") ? "sql" : null;
    if (!kind) continue;
    out.push({ id, kind, content: readFileSync(resolved, "utf8") });
  }
  return out;
}

function readPythonDir(dir: string): Record<string, string> {
  const out: Record<string, string> = {};
  const walk = (current: string, prefix: string) => {
    for (const entry of readdirSync(current, { withFileTypes: true })) {
      const full = join(current, entry.name);
      if (entry.isDirectory()) {
        walk(full, prefix ? `${prefix}/${entry.name}` : entry.name);
        continue;
      }
      if (!entry.isFile() || !entry.name.endsWith(".py")) continue;
      const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
      const mod = rel.replace(/\.py$/, "").replace(/\//g, ".");
      const src = readFileSync(full, "utf8");
      out[mod] = src;
      const base = entry.name.replace(/\.py$/, "");
      if (!(base in out)) out[base] = src;
    }
  };
  walk(dir, "");
  return out;
}
