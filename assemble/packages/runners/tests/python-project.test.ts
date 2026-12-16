import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { loadPyodide } from "pyodide";
import { describe, expect, it } from "vitest";
import {
  buildPythonProjectSource,
  parsePythonProjectResult,
  type PythonProjectTest,
} from "../src/python-project";

const missionRoot = resolve(
  dirname(fileURLToPath(import.meta.url)),
  "../../../starter-pack/missions/tutorial",
);
function read(relative: string): string {
  return readFileSync(join(missionRoot, relative), "utf8");
}

function tests(): PythonProjectTest[] {
  return [
    { id: "retry-single-write", source: read("tests/test_retry.py") },
    { id: "interleaved-requests", source: read("tests/test_interleaved.py") },
    { id: "key-reuse-new-payload", source: read("tests/test_key_reuse.py") },
  ];
}

async function runProject(source: string) {
  const pyodide = await loadPyodide();
  const raw = await pyodide.runPythonAsync(buildPythonProjectSource({ service: source }, tests()));
  return parsePythonProjectResult(String(raw)).results;
}

describe("starter project checks", () => {
  it("starter code fails both critical tests", async () => {
    const results = await runProject(read("src/service.py"));
    const critical = results.filter(
      (result) => result.id === "retry-single-write" || result.id === "interleaved-requests",
    );
    expect(critical).toHaveLength(2);
    expect(critical.every((result) => !result.passed)).toBe(true);
  }, 120_000);

  it("reference solution passes every test", async () => {
    const results = await runProject(read("solution/src/service.py"));
    expect(results).toHaveLength(3);
    expect(results.every((result) => result.passed)).toBe(true);
  }, 120_000);
});
