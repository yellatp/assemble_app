import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { HomeScreen } from "../src/screens/LearnerScreens";

function renderHome() {
  return renderToStaticMarkup(
    HomeScreen({
      onChooseTarget: vi.fn(),
      onOpenMissions: vi.fn(),
      onViewEvidence: vi.fn(),
    }),
  );
}

describe("HomeScreen", () => {
  it("shows only the learner identity and three cards in order", () => {
    const html = renderHome();
    const ordered = [
      "Your workshop",
      "Graduate with more than knowledge.",
      "<h2>Choose a target</h2>",
      "<h2>Work missions</h2>",
      "<h2>Build evidence</h2>",
    ];
    const indexes = ordered.map((value) => html.indexOf(value));
    expect(indexes.every((index) => index >= 0)).toBe(true);
    expect(indexes).toEqual([...indexes].sort((a, b) => a - b));
    expect(html).toContain("Set the role, level and sector you are working toward.");
    expect(html).toContain("Build on real synthetic systems and improve with each attempt.");
    expect(html).toContain("Turn finished work into a record you can take with you.");
  });

  it("does not render developer status text", () => {
    const html = renderHome();
    for (const forbidden of [
      "Local-first",
      "Config loaded",
      "Sandbox self-tests",
      "Starter proof",
      "dev.assemble.desktop",
    ]) {
      expect(html).not.toContain(forbidden);
    }
  });

  it("lets the learner choose a target", () => {
    const button = renderHome().match(/<button[^>]*>Choose a target<\/button>/)?.[0] ?? "";
    expect(button).not.toContain("disabled");
  });
});
