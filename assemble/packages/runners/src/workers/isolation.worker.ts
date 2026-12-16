import { blockWorkerNetwork, readIsolationFlags } from "../isolation-check";

type IsolationRequest = {
  id: number;
  type: "check";
};

type LoopRequest = {
  id: number;
  type: "loop";
};

type IsolationResponse = {
  id: number;
  result: ReturnType<typeof readIsolationFlags>;
};

const scope = globalThis as unknown as Record<string, unknown>;

self.onmessage = (event: MessageEvent<IsolationRequest | LoopRequest>) => {
  const { id, type } = event.data;
  if (type === "loop") {
    for (;;) {
      void id;
    }
  }
  blockWorkerNetwork(scope);
  const response: IsolationResponse = { id, result: readIsolationFlags(scope) };
  self.postMessage(response);
};
