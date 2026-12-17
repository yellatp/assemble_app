import type { IsolationFlags } from "./isolation-check";
import {
  parsePythonProjectResult,
  type PythonProjectCheck,
  type PythonProjectDataFile,
  type PythonProjectTest,
} from "./python-project";

export type { IsolationFlags } from "./isolation-check";
export type {
  PythonProjectCheck,
  PythonProjectDataFile,
  PythonProjectTest,
} from "./python-project";

export type RunnerOptions = {
  assetBase?: string;
  timeoutMs?: number;
};

export type RunnerCheck = {
  name: string;
  passed: boolean;
  detail: string;
};

export type SelfTestResult = {
  passed: boolean;
  checks: RunnerCheck[];
  durationMs: number;
};

export type TerminationSpikeResult = {
  terminated: boolean;
  elapsedMs: number;
};

type SqlValue = string | number | null | bigint | Uint8Array | Int8Array | ArrayBuffer;

type PythonProbeResult = IsolationFlags & {
  hostFilesBlocked: boolean;
  tauriCommandsBlocked: boolean;
  networkBlocked: boolean;
  sqlite3Available: boolean;
};

type SqlProbeResult = IsolationFlags & {
  version: string;
};

type WorkerResponse<T> = {
  id: number;
  ok: true;
  value: T;
};

type WorkerErrorResponse = {
  id: number;
  ok: false;
  error: string;
};

let nextId = 1;

export function defaultAssetBase(href?: string): string {
  const scope = globalThis as unknown as {
    document?: { baseURI?: string };
    location?: { href?: string };
  };
  const base = href ?? scope.document?.baseURI ?? scope.location?.href;
  return base ? new URL("runners/", new URL("/", base)).href : "runners/";
}

function request<T>(createWorker: () => Worker, message: object, timeoutMs: number): Promise<T> {
  const worker = createWorker();
  const id = nextId++;
  return new Promise<T>((resolve, reject) => {
    const state = {
      settled: false,
      timer: undefined as ReturnType<typeof setTimeout> | undefined,
    };

    const finish = (complete: () => void) => {
      if (state.settled) return;
      state.settled = true;
      clearTimeout(state.timer);
      worker.terminate();
      complete();
    };

    worker.addEventListener(
      "message",
      (event: MessageEvent<WorkerResponse<T> | WorkerErrorResponse>) => {
        if (event.data.id !== id) return;
        finish(() => {
          if (event.data.ok) resolve(event.data.value);
          else reject(new Error(event.data.error));
        });
      },
    );
    worker.addEventListener(
      "error",
      (event) => {
        finish(() => reject(new Error(event.message)));
      },
      { once: true },
    );
    state.timer = setTimeout(() => {
      finish(() => reject(new Error(`Runner timed out after ${timeoutMs} ms`)));
    }, timeoutMs);
    worker.postMessage({ id, ...message });
  });
}

function pythonWorker(): Worker {
  return new Worker(new URL("./workers/python.worker.ts", import.meta.url), { type: "module" });
}

function sqliteWorker(): Worker {
  return new Worker(new URL("./workers/sqlite.worker.ts", import.meta.url), { type: "module" });
}

function isolationWorker(): Worker {
  return new Worker(new URL("./workers/isolation.worker.ts", import.meta.url), { type: "module" });
}

const MAX_RAW_OUTPUT = 64_000;

export function runPython(source: string, options: RunnerOptions = {}): Promise<string> {
  return request<string>(
    pythonWorker,
    { type: "run", assetBase: options.assetBase ?? defaultAssetBase(), source },
    options.timeoutMs ?? 120_000,
  ).then((raw) => (raw.length > MAX_RAW_OUTPUT ? raw.slice(0, MAX_RAW_OUTPUT) : raw));
}

export function runPythonProject(
  files: Record<string, string>,
  tests: PythonProjectTest[],
  data: PythonProjectDataFile[] = [],
  options: RunnerOptions = {},
): Promise<PythonProjectCheck[]> {
  const worker = pythonWorker();
  const assetBase = options.assetBase ?? defaultAssetBase();
  const runBudget = options.timeoutMs ?? 120_000;
  const startupBudget = 120_000;

  return new Promise<PythonProjectCheck[]>((resolve, reject) => {
    const warmupId = nextId++;
    const runId = nextId++;
    let settled = false;
    let startupTimer: ReturnType<typeof setTimeout> | undefined;
    let runTimer: ReturnType<typeof setTimeout> | undefined;

    const finish = (complete: () => void) => {
      if (settled) return;
      settled = true;
      if (startupTimer) clearTimeout(startupTimer);
      if (runTimer) clearTimeout(runTimer);
      worker.terminate();
      complete();
    };
    const fail = (reason: unknown) =>
      finish(() => reject(reason instanceof Error ? reason : new Error(String(reason))));

    startupTimer = setTimeout(
      () => fail(new Error(`Python sandbox startup timed out after ${startupBudget} ms`)),
      startupBudget,
    );

    worker.addEventListener("error", (event) => fail(new Error(event.message)), { once: true });
    worker.addEventListener(
      "message",
      (event: MessageEvent<WorkerResponse<string> | WorkerErrorResponse>) => {
        if (event.data.id === warmupId) {
          clearTimeout(startupTimer);
          startupTimer = undefined;
          if (!event.data.ok) {
            fail(new Error(event.data.error));
            return;
          }
          // Pyodide startup is complete; the mission time limit now applies only
          // to the execution phase.
          runTimer = setTimeout(
            () => fail(new Error(`Runner timed out after ${runBudget} ms`)),
            runBudget,
          );
          worker.postMessage({ id: runId, type: "run-project", assetBase, files, tests, data });
        } else if (event.data.id === runId) {
          finish(() => {
            if (event.data.ok)
              resolve(parsePythonProjectResult(event.data.value as string).results);
            else reject(new Error(event.data.error));
          });
        }
      },
    );

    worker.postMessage({ id: warmupId, type: "warmup", assetBase });
  });
}

export function runSql(
  sql: string,
  options: RunnerOptions = {},
): Promise<Record<string, SqlValue>[]> {
  return request<Record<string, SqlValue>[]>(
    sqliteWorker,
    { type: "run", assetBase: options.assetBase ?? defaultAssetBase(), sql },
    options.timeoutMs ?? 30_000,
  );
}

function runPythonProbe(options: RunnerOptions): Promise<PythonProbeResult> {
  return request<PythonProbeResult>(
    pythonWorker,
    { type: "probe", assetBase: options.assetBase ?? defaultAssetBase() },
    options.timeoutMs ?? 120_000,
  );
}

function runSqlProbe(options: RunnerOptions): Promise<SqlProbeResult> {
  return request<SqlProbeResult>(
    sqliteWorker,
    { type: "probe", assetBase: options.assetBase ?? defaultAssetBase() },
    options.timeoutMs ?? 30_000,
  );
}

export function runTerminationSpike(limitMs = 900): Promise<TerminationSpikeResult> {
  const started = performance.now();
  return request<undefined>(isolationWorker, { type: "loop" }, limitMs).then(
    () => ({ terminated: false, elapsedMs: performance.now() - started }),
    (reason: unknown) => ({
      terminated: reason instanceof Error && reason.message.startsWith("Runner timed out"),
      elapsedMs: performance.now() - started,
    }),
  );
}

function settledValue<T>(result: PromiseSettledResult<T>): T {
  if (result.status === "rejected") throw result.reason;
  return result.value;
}

function failureReason(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason);
}

function makeCheck<T>(
  name: string,
  result: PromiseSettledResult<T>,
  verify: (value: T) => { passed: boolean; detail: string },
): RunnerCheck {
  try {
    return { name, ...verify(settledValue(result)) };
  } catch (reason) {
    return { name, passed: false, detail: failureReason(reason) };
  }
}

export async function runSelfTest(options: RunnerOptions = {}): Promise<SelfTestResult> {
  const started = performance.now();
  const [pythonProbe, pythonSqlite, sqlProbe, sqlRows, termination] = await Promise.allSettled([
    runPythonProbe(options),
    runPython(
      "import sqlite3\nconnection = sqlite3.connect(':memory:')\nstr(connection.execute('select 6 * 7').fetchone()[0])",
      options,
    ),
    runSqlProbe(options),
    runSql("select 40 + 2 as answer", options),
    runTerminationSpike(600),
  ]);

  const checks: RunnerCheck[] = [
    makeCheck("worker isolation", pythonProbe, (value) => ({
      passed: value.workerSeparate,
      detail: `Python worker separate from DOM: ${value.workerSeparate}`,
    })),
    makeCheck("network blocked", pythonProbe, (value) => ({
      passed: value.networkApisBlocked && value.networkBlocked,
      detail: `Worker network APIs removed: ${value.networkApisBlocked}; pyfetch blocked: ${value.networkBlocked}`,
    })),
    makeCheck("host files blocked", pythonProbe, (value) => ({
      passed: value.hostFilesBlocked,
      detail: `Python host-file probes rejected: ${value.hostFilesBlocked}`,
    })),
    makeCheck("Tauri commands blocked", pythonProbe, (value) => ({
      passed: value.tauriCommandsBlocked,
      detail: `Tauri globals absent in worker: ${value.tauriCommandsBlocked}`,
    })),
    makeCheck("offline Python sqlite3", pythonSqlite, (value) => ({
      passed: value.trim() === "42",
      detail: `Python sqlite3 result: ${value.trim() || "empty"}`,
    })),
    makeCheck("offline SQLite WASM", sqlRows, (value) => ({
      passed: value[0]?.answer === 42,
      detail: `SQLite WASM result: ${String(value[0]?.answer ?? "empty")}`,
    })),
    makeCheck("SQLite worker isolation", sqlProbe, (value) => ({
      passed: value.workerSeparate && value.networkApisBlocked && value.tauriCommandsBlocked,
      detail: `SQLite WASM ${value.version}; worker flags: ${JSON.stringify(value)}`,
    })),
    makeCheck("infinite loop termination", termination, (value) => ({
      passed: value.terminated,
      detail: `Terminated in ${Math.round(value.elapsedMs)} ms: ${value.terminated}`,
    })),
  ];

  return {
    passed: checks.every((check) => check.passed),
    checks,
    durationMs: performance.now() - started,
  };
}
