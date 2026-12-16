import { describe, expect, it, vi } from "vitest";

const { attachConsoleMock, errorMock, infoMock } = vi.hoisted(() => ({
  attachConsoleMock: vi.fn(),
  errorMock: vi.fn(),
  infoMock: vi.fn(),
}));

vi.mock("@tauri-apps/plugin-log", () => ({
  attachConsole: attachConsoleMock,
  error: errorMock,
  info: infoMock,
}));

import { logError, startLogging } from "../src/logging";

describe("local logging", () => {
  it("attaches the console and logs startup", async () => {
    const detach = vi.fn();
    attachConsoleMock.mockResolvedValueOnce(detach);
    infoMock.mockResolvedValueOnce(undefined);

    const actualDetach = await startLogging();

    expect(attachConsoleMock).toHaveBeenCalledOnce();
    expect(infoMock).toHaveBeenCalledWith("Assemble skeleton started");
    expect(actualDetach).toBe(detach);
  });

  it("logs errors locally", async () => {
    errorMock.mockResolvedValueOnce(undefined);

    await logError("test failure");

    expect(errorMock).toHaveBeenCalledWith("test failure");
  });
});
