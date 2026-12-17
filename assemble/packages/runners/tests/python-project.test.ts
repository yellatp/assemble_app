import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { loadPyodide } from "pyodide";
import { describe, expect, it } from "vitest";
import {
  MAX_CHECK_OUTPUT,
  buildPythonProjectSource,
  parsePythonProjectResult,
  type PythonProjectDataFile,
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

describe("data delivery", () => {
  it("exposes assemble_data rows and sqlite3 connection", async () => {
    const pyodide = await loadPyodide();
    const data: PythonProjectDataFile[] = [
      { id: "sample", kind: "csv", content: "a,b\n1,2\n3,4\n" },
      {
        id: "seed",
        kind: "sql",
        content: "CREATE TABLE metrics(value INTEGER);\nINSERT INTO metrics VALUES (40), (2);\n",
      },
    ];
    const service = `import assemble_data

def summarize():
    rows = assemble_data.rows("sample")
    assert rows == [{"a": "1", "b": "2"}, {"a": "3", "b": "4"}], rows
    connection = assemble_data.connection()
    return connection.execute("SELECT SUM(value) FROM metrics").fetchone()[0]
`;
    const test: PythonProjectTest = {
      id: "data-test",
      source: "def run():\n    assert service.summarize() == 42\n    return 'ok'\n",
    };
    const raw = await pyodide.runPythonAsync(buildPythonProjectSource({ service }, [test], data));
    const results = parsePythonProjectResult(String(raw)).results;
    expect(results).toHaveLength(1);
    expect(results[0].passed).toBe(true);
  }, 120_000);

  it("caps oversized failure output", async () => {
    const pyodide = await loadPyodide();
    const service = "def run():" + "\n    pass\n";
    const test: PythonProjectTest = {
      id: "boom",
      source: "def run():\n    raise ValueError('x' * 10000)\n",
    };
    const raw = await pyodide.runPythonAsync(buildPythonProjectSource({ service }, [test]));
    const results = parsePythonProjectResult(String(raw)).results;
    expect(results[0].passed).toBe(false);
    expect(results[0].output.length).toBeLessThanOrEqual(MAX_CHECK_OUTPUT);
  }, 120_000);
});
