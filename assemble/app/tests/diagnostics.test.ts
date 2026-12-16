import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DiagnosticsChecks } from "../src/screens/DiagnosticsChecks";

describe("DiagnosticsChecks", () => {
  it("waits for the learner to run checks", () => {
    const html = renderToStaticMarkup(createElement(DiagnosticsChecks));
    expect(html).toContain("Run checks");
    expect(html).not.toContain("Sandbox self-tests");
    expect(html).not.toContain("Starter proof");
  });
});
