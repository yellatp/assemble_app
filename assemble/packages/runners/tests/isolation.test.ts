import { describe, expect, it } from "vitest";
import { blockWorkerNetwork, readIsolationFlags } from "../src/isolation-check";

describe("isolation flags", () => {
  it("reports a clean worker scope", () => {
    expect(readIsolationFlags({})).toEqual({
      workerSeparate: true,
      tauriCommandsBlocked: true,
      hostFilesBlocked: true,
      networkApisBlocked: true,
    });
  });

  it("detects exposed host, Tauri and network capabilities", () => {
    const scope = {
      document: {},
      __TAURI_INTERNALS__: {},
      process: {},
      fetch: () => undefined,
    };
    expect(readIsolationFlags(scope)).toEqual({
      workerSeparate: false,
      tauriCommandsBlocked: false,
      hostFilesBlocked: false,
      networkApisBlocked: false,
    });
  });

  it("removes network APIs from the worker scope", () => {
    const scope: Record<string, unknown> = {
      fetch: () => undefined,
      XMLHttpRequest: class {},
      WebSocket: class {},
    };
    blockWorkerNetwork(scope);
    expect(scope.fetch).toBeUndefined();
    expect(scope.XMLHttpRequest).toBeUndefined();
    expect(scope.WebSocket).toBeUndefined();
    expect(readIsolationFlags(scope).networkApisBlocked).toBe(true);
  });
});
