import sqlite3InitModule, { type Sqlite3Static, type SqlValue } from "@sqlite.org/sqlite-wasm";
import { blockWorkerNetwork, readIsolationFlags } from "../isolation-check";

type ProbeRequest = {
  id: number;
  type: "probe";
  assetBase: string;
};

type RunRequest = {
  id: number;
  type: "run";
  assetBase: string;
  sql: string;
};

type ProbeResult = ReturnType<typeof readIsolationFlags> & {
  version: string;
};

type SuccessResponse = {
  id: number;
  ok: true;
  value: string | ProbeResult | Record<string, SqlValue>[];
};

type ErrorResponse = {
  id: number;
  ok: false;
  error: string;
};

type SqliteInit = (options: { locateFile: (path: string) => string }) => Promise<Sqlite3Static>;

const scope = globalThis as unknown as Record<string, unknown>;

let sqlitePromise: Promise<Sqlite3Static> | null = null;

async function getSqlite(assetBase: string): Promise<Sqlite3Static> {
  if (!sqlitePromise) {
    const init = sqlite3InitModule as unknown as SqliteInit;
    sqlitePromise = init({
      locateFile: () => new URL("sqlite-wasm/sqlite3.wasm", assetBase).href,
    });
  }
  const sqlite3 = await sqlitePromise;
  blockWorkerNetwork(scope);
  return sqlite3;
}

async function probe(assetBase: string): Promise<ProbeResult> {
  const sqlite3 = await getSqlite(assetBase);
  return { ...readIsolationFlags(scope), version: sqlite3.version.libVersion };
}

async function run(sql: string, assetBase: string): Promise<Record<string, SqlValue>[]> {
  const sqlite3 = await getSqlite(assetBase);
  const db = new sqlite3.oo1.DB(":memory:", "ct");
  try {
    return db.exec(sql, { rowMode: "object", returnValue: "resultRows" });
  } finally {
    db.close();
  }
}

self.onmessage = async (event: MessageEvent<ProbeRequest | RunRequest>) => {
  const { id, assetBase } = event.data;
  try {
    const value =
      event.data.type === "probe" ? await probe(assetBase) : await run(event.data.sql, assetBase);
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
