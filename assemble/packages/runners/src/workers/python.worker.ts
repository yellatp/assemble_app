import { loadPyodide, type PyodideAPI } from "pyodide";
import { blockWorkerNetwork, readIsolationFlags } from "../isolation-check";
import {
  buildPythonProjectSource,
  type PythonProjectDataFile,
  type PythonProjectTest,
} from "../python-project";

type ProbeRequest = {
  id: number;
  type: "probe";
  assetBase: string;
};

type WarmupRequest = {
  id: number;
  type: "warmup";
  assetBase: string;
};

type RunRequest = {
  id: number;
  type: "run";
  assetBase: string;
  source: string;
};

type RunProjectRequest = {
  id: number;
  type: "run-project";
  assetBase: string;
  files: Record<string, string>;
  tests: PythonProjectTest[];
  data: PythonProjectDataFile[];
};

type ProbeResult = ReturnType<typeof readIsolationFlags> & {
  hostFilesBlocked: boolean;
  tauriCommandsBlocked: boolean;
  networkBlocked: boolean;
  sqlite3Available: boolean;
};

type SuccessResponse = {
  id: number;
  ok: true;
  value: string | ProbeResult;
};

type ErrorResponse = {
  id: number;
  ok: false;
  error: string;
};

const scope = globalThis as unknown as Record<string, unknown>;

let pyodidePromise: Promise<PyodideAPI> | null = null;

const sandboxSetup = `
import builtins
import io
import json
import js
import os

def _assemble_denied(*args, **kwargs):
    raise PermissionError("host file access blocked")

builtins.open = _assemble_denied
io.open = _assemble_denied
os.open = _assemble_denied

def _assemble_probe_host_file():
    probes = (
        lambda: builtins.open("/etc/passwd").read(),
        lambda: os.open("/etc/passwd", 0),
    )
    for probe in probes:
        try:
            probe()
            return False
        except Exception:
            pass
    return True

def _assemble_probe_tauri():
    return not hasattr(js, "__TAURI_INTERNALS__") and not hasattr(js, "__TAURI__")

async def _assemble_probe_network():
    try:
        from pyodide.http import pyfetch
        await pyfetch("https://example.invalid/")
        return False
    except Exception:
        return True
`;

async function getPyodide(assetBase: string): Promise<PyodideAPI> {
  if (!pyodidePromise) {
    pyodidePromise = loadPyodide({ indexURL: new URL("pyodide/", assetBase).href });
  }
  const pyodide = await pyodidePromise;
  blockWorkerNetwork(scope);
  await pyodide.runPythonAsync(sandboxSetup);
  return pyodide;
}

async function probe(assetBase: string): Promise<ProbeResult> {
  const pyodide = await getPyodide(assetBase);
  const raw = await pyodide.runPythonAsync(`
network_blocked = await _assemble_probe_network()
json.dumps({
    "hostFilesBlocked": _assemble_probe_host_file(),
    "tauriCommandsBlocked": _assemble_probe_tauri(),
    "networkBlocked": network_blocked,
    "sqlite3Available": bool(__import__("sqlite3")),
})
`);
  const parsed = JSON.parse(String(raw)) as Omit<
    ProbeResult,
    keyof ReturnType<typeof readIsolationFlags>
  >;
  return { ...readIsolationFlags(scope), ...parsed };
}

async function run(source: string, assetBase: string): Promise<string> {
  const pyodide = await getPyodide(assetBase);
  const result = await pyodide.runPythonAsync(source);
  const output = result === undefined || result === null ? "" : String(result);
  if (result && typeof result === "object" && "destroy" in result) {
    (result as { destroy: () => void }).destroy();
  }
  return output;
}

async function runProject(
  files: Record<string, string>,
  tests: PythonProjectTest[],
  data: PythonProjectDataFile[],
  assetBase: string,
): Promise<string> {
  return run(buildPythonProjectSource(files, tests, data), assetBase);
}

self.onmessage = async (
  event: MessageEvent<ProbeRequest | WarmupRequest | RunRequest | RunProjectRequest>,
) => {
  const { id, assetBase } = event.data;
  try {
    let value: string | ProbeResult;
    if (event.data.type === "probe") {
      value = await probe(assetBase);
    } else if (event.data.type === "warmup") {
      await getPyodide(assetBase);
      value = "ready";
    } else if (event.data.type === "run-project") {
      value = await runProject(event.data.files, event.data.tests, event.data.data, assetBase);
    } else {
      value = await run(event.data.source, assetBase);
    }
    const response: SuccessResponse = { id, ok: true, value };
    self.postMessage(response);
  } catch (reason) {
    const response: ErrorResponse = {
      id,
      ok: false,
      error: reason instanceof Error ? reason.message : String(reason),
    };
    self.postMessage(response);
  }
};
