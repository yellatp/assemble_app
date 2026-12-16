import { describe, expect, it } from "vitest";
import { defaultAssetBase } from "../src/index";

describe("runner asset base", () => {
  it("resolves assets from the origin root on nested routes", () => {
    expect(defaultAssetBase("http://tauri.localhost/settings/diagnostics")).toBe(
      "http://tauri.localhost/runners/",
    );
    expect(defaultAssetBase("http://localhost:1420/home")).toBe("http://localhost:1420/runners/");
  });
});
