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

  it("network APIs cannot be restored once removed", () => {
    const scope: Record<string, unknown> = {};
    blockWorkerNetwork(scope);
    expect(() =>
      Object.defineProperty(scope, "fetch", { configurable: true, value: () => undefined }),
    ).toThrow();
    // Assignment throws in strict mode and is silently ignored in sloppy mode;
    // either way the API stays removed.
    try {
      (scope as { fetch?: unknown }).fetch = () => undefined;
    } catch {
      // strict-mode TypeError is expected
    }
    expect(scope.fetch).toBeUndefined();
    expect(readIsolationFlags(scope).networkApisBlocked).toBe(true);
  });

  it("all three network APIs are non-configurable", () => {
    const scope: Record<string, unknown> = {};
    blockWorkerNetwork(scope);
    for (const name of ["fetch", "XMLHttpRequest", "WebSocket"] as const) {
      const descriptor = Object.getOwnPropertyDescriptor(scope, name);
      expect(descriptor?.configurable).toBe(false);
      expect(descriptor?.writable).toBe(false);
    }
  });
});
