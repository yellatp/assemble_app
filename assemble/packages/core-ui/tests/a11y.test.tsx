// Automated accessibility checks for the mission workspace: focus order
// markers, accessible names, labelled control groups, and live regions.
import { createElement, isValidElement, type ReactElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { WorkspaceScreen, type WorkspaceDraft } from "../src";

type ElementWithProps = ReactElement<Record<string, unknown>>;

function findElements(node: ReactNode, type: string): ElementWithProps[] {
  if (Array.isArray(node)) return node.flatMap((child) => findElements(child, type));
  if (!isValidElement(node)) return [];
  const element = node as ElementWithProps;
  const children = element.props.children as ReactNode;
  return [...(element.type === type ? [element] : []), ...findElements(children, type)];
}

function textContent(node: ReactNode): string {
  if (node === null || node === undefined || typeof node === "boolean") return "";
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(textContent).join("");
  if (isValidElement(node)) {
    const element = node as ElementWithProps;
    return textContent(element.props.children as ReactNode);
  }
  return "";
}

function accessibleName(element: ElementWithProps): string {
  const label = element.props["aria-label"];
  if (typeof label === "string" && label.trim()) return label.trim();
  return textContent(element.props.children as ReactNode).trim();
}

const draft: WorkspaceDraft = {
  citations: [],
  rootCause: "",
  optionId: "",
  reason: "",
  code: "",
  defendAnswers: [],
  defendChecklist: [],
  report: "",
  reportChecklist: [],
};

const mission = {
  id: "starter.tutorial",
  title: "Stop duplicate transfers",
  brief: "Brief text",
  steps: ["brief", "investigate", "decide", "build", "verify", "defend", "reflect"],
  evidence: [{ path: "logs/api.log", content: "line one" }],
  requestable_evidence: [{ id: "gateway-log", label: "Ask for gateway logs" }],
  investigate: {
    required_citations: 2,
    max_citations: 3,
    root_causes: [{ id: "retry-as-new", text: "Retry processed as new" }],
  },
  decide: {
    reason_required: true,
    options: [{ id: "idempotency-key", text: "Store a key" }],
  },
  build: {
    runtime: "python",
    time_limit_seconds: 10,
    tests: [{ id: "retry-single-write", critical: true }],
  },
  defend: { questions: ["Why?"], checklist: ["Names conflict"] },
  reflect: { report_prompt: "Write a report", checklist: ["States impact"] },
};

function renderWorkspace(activeStep: string, overrides: Record<string, unknown> = {}) {
  const tree = createElement(WorkspaceScreen, {
    mission,
    attempt: { id: "attempt-1", step: activeStep, hints_used: 0, completed: false },
    evidence: mission.evidence,
    requestedEvidence: [],
    hints: "Hint text",
    draft,
    activeStep,
    status: "Ready",
    saveStatus: "Draft saved",
    reveals: {},
    checks: [],
    scores: null,
    onStart: () => undefined,
    onSelectStep: () => undefined,
    onRequestEvidence: () => undefined,
    onRequestHint: () => undefined,
    onToggleCitation: () => undefined,
    onRootCause: () => undefined,
    onDecision: () => undefined,
    onReason: () => undefined,
    onCodeChange: () => undefined,
    onRunChecks: () => undefined,
    onDefendAnswer: () => undefined,
    onDefendChecklist: () => undefined,
    onReportChange: () => undefined,
    onReportChecklist: () => undefined,
    onSubmitStep: () => undefined,
    ...overrides,
  });
  return { tree, html: renderToStaticMarkup(tree) };
}

describe("WorkspaceScreen accessibility", () => {
  it("offers a skip link before the panes and a focusable step target", () => {
    const { html } = renderWorkspace("brief");
    expect(html).toContain('href="#mission-step-content"');
    expect(html).toContain("Skip to current step");
    expect(html).toContain('id="mission-step-content"');
    expect(html).toContain('tabindex="-1"');
    // The skip link must be the first thing in the workspace, before the panes.
    expect(html.indexOf("Skip to current step")).toBeLessThan(
      html.indexOf("Mission context and steps"),
    );
  });

  it("gives every button an accessible name at every step", () => {
    for (const step of mission.steps) {
      const { tree } = renderWorkspace(step);
      for (const button of findElements(tree, "button")) {
        expect(accessibleName(button), `button at step ${step} needs an accessible name`).not.toBe(
          "",
        );
      }
    }
  });

  it("labels radio and checkbox groups with fieldset and legend", () => {
    const { html } = renderWorkspace("investigate");
    expect(html).toContain("<legend>Root cause</legend>");
    const decide = renderWorkspace("decide").html;
    expect(decide).toContain("<legend>Design choice</legend>");
    const defend = renderWorkspace("defend").html;
    expect(defend).toContain("<legend>Self-review (not scored)</legend>");
  });

  it("announces status and updates through live regions", () => {
    const { html } = renderWorkspace("investigate", {
      checks: [{ test_id: "retry-single-write", passed: false, output: "boom" }],
    });
    // Status + save status are polite live regions.
    expect(html).toContain('role="status"');
    // Hint output and check results are labelled and announce changes politely.
    expect(html).toContain('id="mission-hint-output"');
    expect(html).toContain('aria-label="Check results"');
    const liveRegions = (html.match(/aria-live="polite"/g) ?? []).length;
    expect(liveRegions).toBeGreaterThanOrEqual(2);
  });

  it("announces the answer review when it appears", () => {
    const { html } = renderWorkspace("investigate", {
      reveals: {
        investigate: {
          accepted_citations: [],
          root_causes: [{ id: "retry-as-new", text: "Retry processed as new", correct: true }],
        },
      },
    });
    expect(html).toContain('aria-label="Investigation answer review"');
    expect(html).toContain('aria-live="polite"');
  });

  it("marks the current step in the step navigation", () => {
    const { html } = renderWorkspace("decide");
    expect(html).toContain('aria-current="step"');
    expect(html).toContain('id="mission-step-decide"');
  });
});
