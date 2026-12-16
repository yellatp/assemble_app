import { describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
}));

import { loadAppConfig } from "../src/config";

describe("loadAppConfig", () => {
  it("invokes the Rust app config command", async () => {
    const expected = {
      name: "Assemble",
      bundleIdentifier: "dev.assemble.desktop",
      maxSectors: 1,
      catalogUrl: "https://example.invalid/assemble/catalog.json",
      catalogPublicKey: "REPLACE_ME",
    };
    invokeMock.mockResolvedValueOnce(expected);

    await expect(loadAppConfig()).resolves.toEqual(expected);
    expect(invokeMock).toHaveBeenCalledWith("get_app_config");
  });
});
