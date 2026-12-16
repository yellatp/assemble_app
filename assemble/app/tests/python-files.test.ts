import { describe, expect, it } from "vitest";
import { buildPythonModules } from "../src/python-files";

describe("python modules", () => {
  it("ignores non-Python starter files", () => {
    const modules = buildPythonModules(
      [
        { path: "src/README.md", content: "Holds the learner starter service.py." },
        { path: "src/service.py", content: "original" },
      ],
      "src/service.py",
      "edited",
    );

    expect(modules).toEqual({ service: "edited" });
  });
});
