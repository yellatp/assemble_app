export type IsolationFlags = {
  workerSeparate: boolean;
  tauriCommandsBlocked: boolean;
  hostFilesBlocked: boolean;
  networkApisBlocked: boolean;
};

export function blockWorkerNetwork(scope: Record<string, unknown>): void {
  // Non-configurable + non-writable so learner code cannot restore the APIs it
  // would need to reach the network.
  const removed = { configurable: false, writable: false, value: undefined };
  Object.defineProperty(scope, "fetch", removed);
  Object.defineProperty(scope, "XMLHttpRequest", removed);
  Object.defineProperty(scope, "WebSocket", removed);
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
