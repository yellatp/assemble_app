export type PythonProjectTest = {
  id: string;
  source: string;
};

export type PythonProjectDataFile = {
  id: string;
  kind: "csv" | "sql";
  content: string;
};

export type PythonProjectCheck = {
  id: string;
  passed: boolean;
  output: string;
};

// Bound the failure message a learner can surface through a test, so a run that
// raises an enormous exception cannot produce an enormous result blob.
export const MAX_CHECK_OUTPUT = 2000;

export type PythonProjectResult = {
  results: PythonProjectCheck[];
};

export function buildPythonProjectSource(
  files: Record<string, string>,
  tests: PythonProjectTest[],
  data: PythonProjectDataFile[] = [],
): string {
  const dataMap: Record<string, { kind: string; content: string }> = {};
  for (const entry of data) {
    dataMap[entry.id] = { kind: entry.kind, content: entry.content };
  }
  const project = JSON.stringify(JSON.stringify({ files, tests, data: dataMap }));
  return `import json
import sys
import types
import csv
import io
import sqlite3

__assemble_project = json.loads(${project})
__assemble_data_files = __assemble_project.get("data") or {}

def __assemble_rows(__assemble_name):
    __assemble_entry = __assemble_data_files.get(__assemble_name)
    if __assemble_entry is None:
        raise KeyError("unknown data file: " + repr(__assemble_name))
    if __assemble_entry.get("kind") != "csv":
        raise ValueError("data file is not CSV: " + repr(__assemble_name))
    return list(csv.DictReader(io.StringIO(__assemble_entry.get("content", ""))))

def __assemble_connection():
    __assemble_conn = sqlite3.connect(":memory:")
    __assemble_conn.row_factory = sqlite3.Row
    for __assemble_name, __assemble_entry in __assemble_data_files.items():
        if __assemble_entry.get("kind") == "sql":
            __assemble_conn.executescript(__assemble_entry.get("content", ""))
    return __assemble_conn

__assemble_data_module = types.ModuleType("assemble_data")
__assemble_data_module.rows = __assemble_rows
__assemble_data_module.connection = __assemble_connection
sys.modules["assemble_data"] = __assemble_data_module

__assemble_modules = {}
for __assemble_name, __assemble_source in __assemble_project["files"].items():
    __assemble_module = types.ModuleType(__assemble_name)
    sys.modules[__assemble_name] = __assemble_module
    exec(compile(__assemble_source, __assemble_name, "exec"), __assemble_module.__dict__)
    __assemble_modules[__assemble_name] = __assemble_module

service = __assemble_modules.get("service")
__assemble_results = []
for __assemble_test in __assemble_project["tests"]:
    __assemble_test_id = __assemble_test["id"]
    try:
        __assemble_scope = {"__name__": "__assemble_test__", "service": service}
        exec(compile(__assemble_test["source"], __assemble_test_id, "exec"), __assemble_scope)
        __assemble_scope["run"]()
        __assemble_results.append({"id": __assemble_test_id, "passed": True, "output": "passed"})
    except BaseException as __assemble_error:
        __assemble_results.append({"id": __assemble_test_id, "passed": False, "output": str(__assemble_error)[:2000]})

json.dumps({"results": __assemble_results})`;
}

export function parsePythonProjectResult(raw: string): PythonProjectResult {
  const parsed = JSON.parse(raw) as { results?: unknown };
  if (!Array.isArray(parsed.results)) {
    throw new Error("Python project runner returned no results");
  }
  return {
    results: parsed.results.map((value) => {
      const result = value as { id?: unknown; passed?: unknown; output?: unknown };
      if (
        typeof result.id !== "string" ||
        typeof result.passed !== "boolean" ||
        typeof result.output !== "string"
      ) {
        throw new Error("Python project runner returned an invalid result");
      }
      return { id: result.id, passed: result.passed, output: result.output };
    }),
  };
}
