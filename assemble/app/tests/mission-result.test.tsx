import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { MissionResultScreen } from "../src/screens/MissionResultScreen";

const tests = [
  { id: "retry-single-write", source: "critical test", critical: true },
  { id: "key-reuse-new-payload", source: "noncritical test", critical: false },
];

describe("MissionResultScreen", () => {
  it("shows three scores, Pass, and no failed checks", () => {
    const html = renderToStaticMarkup(
      createElement(MissionResultScreen, {
        scores: {
          thinking: 100,
          judgment: 90,
          practical: 100,
          critical_passed: true,
          passed: true,
        },
        checks: [
          { test_id: "retry-single-write", passed: true, output: "ok" },
          { test_id: "key-reuse-new-payload", passed: true, output: "ok" },
        ],
        tests,
        onReviewWork: () => undefined,
        onRetry: () => undefined,
      }),
    );

    expect(html).toContain("Pass");
    expect(html).toContain("100 / 100");
    expect(html).toContain("90 / 100");
    expect(html).toContain("No failed checks.");
  });

  it("shows Not yet and failed-check details", () => {
    const html = renderToStaticMarkup(
      createElement(MissionResultScreen, {
        scores: {
          thinking: 100,
          judgment: 50,
          practical: 100,
          critical_passed: false,
          passed: false,
        },
        checks: [{ test_id: "retry-single-write", passed: false, output: "duplicate write" }],
        tests,
        onReviewWork: () => undefined,
        onRetry: () => undefined,
      }),
    );

    expect(html).toContain("Not yet");
    expect(html).toContain("50 / 100");
    expect(html).toContain("retry-single-write");
    expect(html).toContain("(critical)");
    expect(html).toContain("duplicate write");
  });
});
