export type PythonProjectTest = {
  id: string;
  source: string;
};

export type PythonProjectCheck = {
  id: string;
  passed: boolean;
  output: string;
};

export type PythonProjectResult = {
  results: PythonProjectCheck[];
};

export function buildPythonProjectSource(
  files: Record<string, string>,
  tests: PythonProjectTest[],
): string {
  const project = JSON.stringify(JSON.stringify({ files, tests }));
  return `import json
import sys
import types

__assemble_project = json.loads(${project})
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
        __assemble_results.append({"id": __assemble_test_id, "passed": False, "output": str(__assemble_error)})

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
