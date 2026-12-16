export type IsolationFlags = {
  workerSeparate: boolean;
  tauriCommandsBlocked: boolean;
  hostFilesBlocked: boolean;
  networkApisBlocked: boolean;
};

export function blockWorkerNetwork(scope: Record<string, unknown>): void {
  Object.defineProperty(scope, "fetch", { configurable: true, value: undefined });
  Object.defineProperty(scope, "XMLHttpRequest", { configurable: true, value: undefined });
  Object.defineProperty(scope, "WebSocket", { configurable: true, value: undefined });
}

export function readIsolationFlags(scope: Record<string, unknown>): IsolationFlags {
  return {
    workerSeparate: !("document" in scope),
    tauriCommandsBlocked:
      !("__TAURI_INTERNALS__" in scope) && !("__TAURI__" in scope) && !("invoke" in scope),
    hostFilesBlocked:
      !("process" in scope) && !("require" in scope) && !("fs" in scope) && !("node:fs" in scope),
    networkApisBlocked:
      typeof scope.fetch === "undefined" &&
      typeof scope.XMLHttpRequest === "undefined" &&
      typeof scope.WebSocket === "undefined",
  };
}
