import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import type { RoleCatalogView, TargetView } from "../src/mission-api";
import {
  emptyProfileDraft,
  OnboardingScreen,
  ProfileFields,
  TargetTabs,
  validateProfileDraft,
  validateTargetDraft,
  withToggledSector,
  type OnboardingStep,
} from "../src/screens/LearnerScreens";

const catalog: RoleCatalogView = {
  families: [{ id: "family-fixture", title: "Fixture family", available: true }],
  specializations: [
    {
      id: "role-fixture",
      familyId: "family-fixture",
      title: "Fixture role",
      available: true,
      bands: ["entry", "practitioner"],
      sectorsWithMissions: ["sector-fixture-a", "sector-fixture-b"],
      skills: [],
    },
  ],
  sectors: [
    { id: "sector-fixture-a", title: "Sector one", available: true },
    { id: "sector-fixture-b", title: "Sector two", available: true },
  ],
};

function target(id: string, sectorId: string, active: boolean, position: number): TargetView {
  return {
    id,
    profileId: "profile-fixture",
    specializationId: "role-fixture",
    experienceBand: "entry",
    primarySector: sectorId,
    secondarySector: null,
    targetDate: null,
    position,
    createdAt: "2026-11-30T00:00:00Z",
    archivedAt: null,
    active,
  };
}

const baseProps = {
  catalog,
  profile: null,
  targets: [],
  onExit: vi.fn(),
  onSaveProfile: vi.fn(async () => {}),
  onSaveTarget: vi.fn(async () => {}),
};

function renderOnboarding(step: OnboardingStep): string {
  return renderToStaticMarkup(
    createElement(OnboardingScreen, {
      ...baseProps,
      onStepChange: vi.fn(),
      step,
    }),
  );
}

describe("OnboardingScreen", () => {
  it("renders the welcome step with progress and exact learner promises", () => {
    const html = renderOnboarding("welcome");
    const labels = ["Welcome", "Profile", "First target", "Finish"].map((label) =>
      html.indexOf(label),
    );
    expect(labels.every((index) => index >= 0)).toBe(true);
    expect(labels).toEqual([...labels].sort((left, right) => left - right));
    expect(html).toContain("Step 1 of 4");
    expect(html).toContain("never too late to unlearn and re-learn.");
    expect(html).toContain(
      "Graduate with more than knowledge. Develop the thinking, judgment, and practical capabilities to operate in a professional environment.",
    );
    expect(html).toContain("Everything you do here stays on this computer.");
    expect(html).toContain(">Back</button>");
    expect(html).toContain(">Continue</button>");
    expect(html).not.toContain("Privacy-conscious");
    expect(html).not.toContain("Starter proof");
  });

  it("renders the profile step with the approved choices", () => {
    const html = renderOnboarding("profile");
    expect(html).toContain("Step 2 of 4");
    expect(html).toContain('value="career_switcher"');
    expect(html).toContain("Changing careers");
    expect(html).toContain('value="orange"');
    expect(html).toContain('value="teal"');
    expect(html).toContain('value="yellow"');
    expect(html).toContain('value="navy"');
    expect(html).toContain('min="1"');
    expect(html).toContain('max="40"');
  });

  it("renders the first target step from catalog options", () => {
    const html = renderOnboarding("target");
    expect(html).toContain("Step 3 of 4");
    expect(html).toContain("Fixture family");
    expect(html).toContain("Fixture role");
    expect(html).toContain("Sector one");
    expect(html).toContain("Sector two");
    expect(html).toContain("Target date, optional");
    expect(html).not.toContain("Backend");
    expect(html).not.toContain("Banking");
    expect(html).not.toContain("Healthcare");
  });

  it("renders the finish step with a home action", () => {
    const html = renderOnboarding("finish");
    expect(html).toContain("Step 4 of 4");
    expect(html).toContain(">Go to Home</button>");
    expect(html).not.toContain(">Continue</button>");
  });
});

describe("TargetTabs", () => {
  it("renders active target tabs from injected catalog data", () => {
    const html = renderToStaticMarkup(
      createElement(TargetTabs, {
        catalog,
        onSelect: vi.fn(),
        targets: [
          target("target-a", "sector-fixture-a", true, 0),
          target("target-b", "sector-fixture-b", false, 1),
        ],
      }),
    );
    expect(html).toContain('aria-label="Targets"');
    expect(html).toContain("Fixture role + Sector one");
    expect(html).toContain("Fixture role + Sector two");
    expect(html).toContain("target-tab active");
    expect(html).toContain('aria-selected="true"');
    expect(html).not.toContain("Backend");
    expect(html).not.toContain("Banking");
    expect(html).not.toContain("Healthcare");
  });

  it("renders Backend plus Banking and Healthcare as two switchable top-bar tabs", () => {
    const switchCatalog: RoleCatalogView = {
      families: [{ id: "sde", title: "Assemble SDE", available: true }],
      specializations: [
        {
          id: "sde.backend",
          familyId: "sde",
          title: "Backend Engineer",
          available: true,
          bands: ["entry"],
          sectorsWithMissions: ["banking", "healthcare"],
          skills: [],
        },
      ],
      sectors: [
        { id: "banking", title: "Banking", available: true },
        { id: "healthcare", title: "Healthcare", available: true },
      ],
    };
    const html = renderToStaticMarkup(
      createElement(TargetTabs, {
        catalog: switchCatalog,
        onSelect: vi.fn(),
        targets: [
          {
            ...target("banking-target", "banking", true, 0),
            specializationId: "sde.backend",
          },
          {
            ...target("healthcare-target", "healthcare", false, 1),
            specializationId: "sde.backend",
          },
        ],
      }),
    );
    expect(html).toContain("Backend Engineer + Banking");
    expect(html).toContain("Backend Engineer + Healthcare");
    expect(html.match(/role="tab"/g)).toHaveLength(2);
    expect(html.match(/aria-selected="true"/g)).toHaveLength(1);
  });
});

describe("learner form validation", () => {
  it("shows profile validation messages and hour bounds", () => {
    const draft = { ...emptyProfileDraft(), displayName: "" };
    const errors = validateProfileDraft(draft);
    const html = renderToStaticMarkup(
      createElement(ProfileFields, {
        errors,
        idPrefix: "validation",
        onChange: vi.fn(),
        value: draft,
      }),
    );
    expect(errors).toContain("Add your name so we know what to call you.");
    expect(html).toContain("Add your name so we know what to call you.");
    expect(html).toContain('role="alert"');
    expect(html).toContain('min="1"');
    expect(html).toContain('max="40"');
  });

  it("validates target options against the role catalog", () => {
    expect(
      validateTargetDraft({ ...targetDraftFixture(), specializationId: "missing" }, catalog),
    ).toContain("Choose a role that is ready to use.");
    expect(validateTargetDraft(targetDraftFixture(), catalog)).toEqual([]);
  });

  it("makes the first chosen sector primary and the second secondary", () => {
    const first = withToggledSector(targetDraftFixture(), "sector-fixture-b");
    expect(first.primarySector).toBe("sector-fixture-b");
    expect(first.secondarySector).toBeNull();

    const second = withToggledSector(first, "sector-fixture-a");
    expect(second.primarySector).toBe("sector-fixture-b");
    expect(second.secondarySector).toBe("sector-fixture-a");

    const removed = withToggledSector(second, "sector-fixture-b");
    expect(removed.primarySector).toBe("sector-fixture-a");
    expect(removed.secondarySector).toBeNull();
  });
});

function targetDraftFixture() {
  return {
    familyId: "family-fixture",
    specializationId: "role-fixture",
    experienceBand: "entry",
    primarySector: null,
    secondarySector: null,
    targetDate: "",
  };
}
