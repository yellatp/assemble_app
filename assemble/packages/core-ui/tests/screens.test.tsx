import { createElement, isValidElement, type ReactElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import {
  DiagnosticScreen,
  DownloadsScreen,
  MissionBoardScreen,
  PassportScreen,
  SetupScreen,
  WorkspaceScreen,
  type DownloadsCatalog,
  type DownloadsInstallReport,
  type DownloadsInstalledPack,
  type DownloadsProps,
  type MissionBoardSummary,
  type PassportViewData,
  type SetupViewData,
  type WorkspaceDraft,
} from "../src";

type ElementWithProps = ReactElement<Record<string, unknown>>;

function findElements(node: ReactNode, type: string): ElementWithProps[] {
  if (Array.isArray(node)) return node.flatMap((child) => findElements(child, type));
  if (!isValidElement(node)) return [];
  const element = node as ElementWithProps;
  const children = element.props.children as ReactNode;
  return [...(element.type === type ? [element] : []), ...findElements(children, type)];
}

function findButton(buttons: ElementWithProps[], label: string): ElementWithProps {
  const button = buttons.find((element) => element.props["aria-label"] === label);
  if (!button) throw new Error(`Missing button: ${label}`);
  return button;
}

const downloadsCatalog: DownloadsCatalog = {
  catalogVersion: 7,
  packs: [
    {
      id: "fixture.pack-a",
      packType: "specialization",
      version: "1.0.0",
      minAppVersion: "0.1.0",
      dependencies: {},
      url: "fixture://pack-a",
      sha256: "abc123",
      sizeBytes: 1024,
    },
    {
      id: "fixture.pack-b",
      packType: "sector",
      version: "1.0.0",
      minAppVersion: "0.1.0",
      dependencies: {},
      url: "fixture://pack-b",
      sha256: "def456",
      sizeBytes: 1024,
    },
  ],
};

const installedDownloadsPacks: DownloadsInstalledPack[] = [
  {
    packId: "fixture.pack-a",
    packType: "specialization",
    version: "1.0.0",
    sha256: "abc123",
    state: "active",
    installedAt: 1,
  },
  {
    packId: "fixture.pack-b",
    packType: "sector",
    version: "1.0.0",
    sha256: "def456",
    state: "active",
    installedAt: 2,
  },
];

const downloadsInstallReport: DownloadsInstallReport = {
  catalogVersion: 7,
  installedPackIds: ["fixture.pack-a", "fixture.pack-b"],
  missionKeys: ["fixture.mission|1.0.0|"],
  deferredPackIds: [],
  activated: true,
};

function makeDownloadsProps(overrides: Partial<DownloadsProps> = {}): DownloadsProps {
  return {
    catalog: downloadsCatalog,
    installedPacks: installedDownloadsPacks,
    report: downloadsInstallReport,
    status: "Delivery is idle.",
    error: null,
    onFetch: () => undefined,
    onInstall: () => undefined,
    onUpdate: () => undefined,
    onRemove: () => undefined,
    onImportBundle: () => undefined,
    ...overrides,
  };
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

const boardMissions: MissionBoardSummary[] = [
  {
    mission_key: "fixture.shared|1.0.0|",
    mission_id: "fixture.shared",
    mission_version: "1.0.0",
    pack_id: "fixture.spec",
    pack_version: "1.2.0",
    title: "General scenario",
    sector_id: null,
    specialization_id: "fixture.spec",
    experience_band: "entry",
    kind: "standard",
    sequence: 1,
    origin: "bundled",
  },
  {
    mission_key: "fixture.shared|1.0.0|fixture-alpha",
    mission_id: "fixture.shared",
    mission_version: "1.0.0",
    pack_id: "fixture.spec",
    pack_version: "1.2.0",
    title: "Loaded scenario",
    sector_id: "fixture-alpha",
    specialization_id: "fixture.spec",
    experience_band: "entry",
    kind: "standard",
    sequence: 1,
    origin: "local",
  },
];

describe("PassportScreen", () => {
  it("shows passport evidence and Phase 8 export controls", () => {
    const passport: PassportViewData = {
      profile: "Local Learner",
      totalHintsUsed: 1,
      selfReviewedCheckpoints: 1,
      installedPacks: [{ packId: "fixture.pack-a", version: "1.0.0", state: "active" }],
      attempts: [
        {
          attempt: {
            missionId: "fixture.m1",
            missionVersion: "1.0.0",
            step: "reflect",
            hintsUsed: 1,
            assisted: false,
            completed: true,
          },
          submissions: [{ step: "reflect", payload: { report: "done" }, isScored: true }],
          scores: [{ dimension: "judgment", value: 5, selfReviewed: true }],
          checks: [{ test_id: "t1", passed: true }],
        },
      ],
    };
    const html = renderToStaticMarkup(
      createElement(PassportScreen, {
        passport,
        status: "Passport loaded.",
        onPrint: () => undefined,
        onExport: () => undefined,
        onExportBackup: () => undefined,
        onRestoreBackup: () => undefined,
        onExportDiagnostics: () => undefined,
      }),
    );
    expect(html).toContain("Passport");
    expect(html).toContain("Print / save as PDF");
    expect(html).toContain("Export diagnostics");
    expect(html).toContain("fixture.m1");
    expect(html).toContain("self-reviewed");
    expect(html).not.toContain("not built yet");
  });
});

describe("DownloadsScreen", () => {
  it("shows learner-facing path status and errors without catalog debug output", () => {
    const html = renderToStaticMarkup(
      createElement(
        DownloadsScreen,
        makeDownloadsProps({
          status: "Installing path…",
          error: "Catalog signature mismatch",
        }),
      ),
    );
    expect(html).toContain("Downloads");
    expect(html).toContain("Installing path…");
    expect(html).toContain('role="alert"');
    expect(html).toContain("Catalog signature mismatch");
    expect(html).toContain("No target selected.");
    expect(html).toContain("This target is ready offline.");
    expect(html).toContain('aria-label="Install selected path"');
    expect(html).toContain('aria-label="Check for path content"');
    expect(html).toContain('aria-label="Import offline bundle"');
    expect(html).not.toContain("Catalog version");
    expect(html).not.toContain("fixture.pack-a");
    expect(html).not.toContain("activated: true");
    expect(html).not.toContain("<pre");
  });

  it("shows empty states until delivery data is available", () => {
    const html = renderToStaticMarkup(
      createElement(
        DownloadsScreen,
        makeDownloadsProps({ catalog: null, installedPacks: [], report: null }),
      ),
    );
    expect(html).toContain("This target is not downloaded yet.");
    expect(html).toContain("No target selected.");
    expect(html).not.toContain("Catalog signature mismatch");
    expect(html).not.toContain("fixture.pack-a");
  });

  it("wires learner-facing delivery actions", () => {
    const onFetch = vi.fn();
    const onInstall = vi.fn();
    const onImportBundle = vi.fn();
    const tree = DownloadsScreen(makeDownloadsProps({ onFetch, onInstall, onImportBundle }));
    const buttons = findElements(tree, "button");

    (findButton(buttons, "Check for path content").props.onClick as () => void)();
    (findButton(buttons, "Install selected path").props.onClick as () => void)();

    expect(onFetch).toHaveBeenCalledTimes(1);
    expect(onInstall).toHaveBeenCalledTimes(1);

    const form = findElements(tree, "form")[0];
    if (!form) throw new Error("Missing offline bundle form");
    const preventDefault = vi.fn();
    const querySelector = vi.fn(() => ({ value: "fixture/bundle.zip" }));
    (form.props.onSubmit as (event: unknown) => void)({
      preventDefault,
      currentTarget: { querySelector },
    });
    expect(preventDefault).toHaveBeenCalledTimes(1);
    expect(querySelector).toHaveBeenCalledWith("input[name='bundlePath']");
    expect(onImportBundle).toHaveBeenCalledWith("fixture/bundle.zip");
  });
});

describe("MissionBoardScreen", () => {
  it("lists loaded mission versions and opens the selected key", () => {
    const html = renderToStaticMarkup(
      createElement(MissionBoardScreen, {
        missions: boardMissions,
        selectedMissionKey: "fixture.shared|1.0.0|fixture-alpha",
        status: "2 mission(s) are ready.",
        onSelect: () => undefined,
      }),
    );
    expect(html).toContain("Missions");
    expect(html).toContain("General scenario");
    expect(html).toContain("Loaded scenario");
    expect(html).toContain('data-mission-key="fixture.shared|1.0.0|fixture-alpha"');
    expect(html).not.toContain("Load local packs");
    expect(html).not.toContain("Version:");
    expect(html).not.toContain("fixture.pack-a");
  });

  it("shows a learner-friendly empty state without developer controls", () => {
    const html = renderToStaticMarkup(
      createElement(MissionBoardScreen, {
        missions: [],
        selectedMissionKey: null,
        status: "No missions are ready yet.",
        onSelect: () => undefined,
      }),
    );
    expect(html).toContain("No missions are ready yet.");
    expect(html).not.toContain("Load local packs");
  });
});

function makeWorkspaceProps(activeStep = "brief") {
  return {
    mission,
    attempt: { id: "attempt-1", step: activeStep, hints_used: 0, completed: false },
    evidence: mission.evidence,
    requestedEvidence: [],
    hints: "",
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
  };
}

describe("WorkspaceScreen", () => {
  it("renders context, evidence/editor, output panes and all seven steps without revealing references", () => {
    const html = renderToStaticMarkup(createElement(WorkspaceScreen, makeWorkspaceProps()));
    expect(html).toContain("Mission context and steps");
    expect(html).toContain("Evidence and editor");
    expect(html).toContain("Output and hints");
    expect(html).toContain("Reasoning record");
    expect(html).toContain('aria-label="Add citation logs/api.log:1"');
    expect(html).toContain('id="evidence-request-gateway-log"');
    for (const step of mission.steps) expect(html).toContain(`mission-step-${step}`);
    expect(html).not.toContain("The retry was processed as a new transfer");
  });

  it("uses a plain textarea editor for Build", () => {
    const html = renderToStaticMarkup(createElement(WorkspaceScreen, makeWorkspaceProps("build")));
    expect(html).toContain('class="workspace-code-editor"');
    expect(html).toContain('aria-label="Mission code editor"');
    expect(html).not.toContain('class="code-editor"');
    expect(html).toContain('id="mission-run-checks"');
  });
});

const setupView: SetupViewData = {
  families: [
    {
      id: "fixture.path",
      displayName: "Fixture Path",
      available: true,
      domains: [{ id: "fixture.domain", displayName: "Fixture Domain", packId: "domain.fixture" }],
      specializations: [
        {
          id: "fixture.specialization",
          displayName: "Fixture Specialization",
          packId: "spec.fixture",
          domainIds: ["fixture.domain"],
          bands: ["entry"],
        },
      ],
    },
    {
      id: "fixture.later",
      displayName: "Fixture Later",
      available: false,
      domains: [],
      specializations: [],
    },
  ],
  sectors: [
    { id: "fixture-alpha", displayName: "Fixture Alpha" },
    { id: "fixture-beta", displayName: "Fixture Beta" },
  ],
  maxSectors: 2,
  neutralPackId: "sector.general",
  selection: {
    familyId: "fixture.path",
    domainId: "fixture.domain",
    specializationId: "fixture.specialization",
    experienceBand: "entry",
    primarySector: "fixture-alpha",
    secondarySector: null,
    packIds: ["spec.fixture", "sector.fixture-alpha"],
  },
  downloadSizeBytes: 2048,
  limitedCoverage: ["fixture-alpha"],
};

describe("SetupScreen", () => {
  it("shows path options, sectors, download size and limited coverage", () => {
    const html = renderToStaticMarkup(
      createElement(SetupScreen, {
        error: null,
        onContinue: () => undefined,
        onSelect: () => undefined,
        status: "Setup loaded",
        view: setupView,
      }),
    );
    expect(html).toContain("Fixture Path");
    expect(html).toContain("Fixture Domain");
    expect(html).toContain("Fixture Specialization");
    expect(html).toContain("Fixture Later");
    expect(html).toContain("Coming later");
    expect(html).toContain("Fixture Alpha");
    expect(html).toContain("Limited coverage: fixture-alpha");
    expect(html).toContain("2.0 KB");
    expect(html).toContain("spec.fixture, sector.fixture-alpha");
  });
});

describe("DiagnosticScreen", () => {
  it("shows diagnostic questions and answers", () => {
    const html = renderToStaticMarkup(
      createElement(DiagnosticScreen, {
        error: null,
        onAnswer: () => undefined,
        onContinue: () => undefined,
        status: "Diagnostic loaded",
        view: {
          specializationId: "fixture.specialization",
          questions: [
            {
              id: "q1",
              prompt: "Fixture question?",
              competency: "diagnosis",
              options: [{ id: "a", text: "Fixture answer" }],
              answer: "a",
            },
          ],
        },
      }),
    );
    expect(html).toContain("Fixture question?");
    expect(html).toContain("diagnosis");
    expect(html).toContain("Fixture answer");
    expect(html).not.toContain("disabled");
  });
});
