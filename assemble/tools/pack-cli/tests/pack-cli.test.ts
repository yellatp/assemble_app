import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { stringify } from "yaml";
import { buildCatalog } from "../src/catalog.ts";
import { validatePath } from "../src/validate.ts";
import { verifyPath } from "../src/verify.ts";

const repoRoot = resolve(import.meta.dirname, "../../..");

function makeTemp() {
  return mkdtempSync(join(tmpdir(), "assemble-pack-cli-"));
}

function writeYaml(file: string, obj: unknown) {
  mkdirSync(resolve(file, ".."), { recursive: true });
  writeFileSync(file, stringify(obj), "utf8");
}

function baseMission(overrides: Record<string, unknown> = {}) {
  return {
    id: "sde.backend.test",
    version: "1.0.0",
    kind: "standard",
    simulation_type: "debug",
    experience_band: "entry",
    sequence: 1,
    requires_sectors: [],
    specialization: "sde.backend",
    requires_capabilities: ["non_repeatable_write"],
    competencies: ["data-integrity"],
    title: "Test mission",
    brief: "brief.md",
    reference_answer: "reference.md",
    hints: "hints.md",
    evidence: ["logs/api.log"],
    evidence_on_request: [],
    investigate: {
      required_citations: 1,
      max_citations: 2,
      accepted_citations: ["logs/api.log:1"],
      root_causes: [
        { id: "a", text: "A", correct: true },
        { id: "b", text: "B", correct: false },
      ],
    },
    decide: {
      reason_required: true,
      options: [
        { id: "a", points: 100, text: "A" },
        { id: "b", points: 0, text: "B" },
      ],
    },
    build: {
      runtime: "document",
      starter: "src",
      solution: "solution",
      time_limit_seconds: 10,
      tests: [],
    },
    defend: { questions: ["Q?"], checklist: ["C"] },
    reflect: { report_prompt: "R", checklist: ["C"] },
    scoring: {
      thinking: { citations: 50, root_cause: 50 },
      judgment: { decision: 100 },
      practical: { tests: 100 },
    },
    ...overrides,
  };
}

function writeMissionFixture(
  root: string,
  missionOverrides: Record<string, unknown> = {},
  options: { published?: boolean } = {},
) {
  const missionDir = join(root, "missions", "m1");
  mkdirSync(join(missionDir, "logs"), { recursive: true });
  mkdirSync(join(missionDir, "src"), { recursive: true });
  mkdirSync(join(missionDir, "solution"), { recursive: true });
  writeFileSync(join(missionDir, "brief.md"), "brief", "utf8");
  writeFileSync(join(missionDir, "reference.md"), "ref", "utf8");
  writeFileSync(join(missionDir, "hints.md"), "hint", "utf8");
  writeFileSync(join(missionDir, "logs", "api.log"), "line1\n", "utf8");
  const mission = baseMission(missionOverrides);
  if (options.published) delete (mission.build as { solution?: string }).solution;
  writeYaml(join(missionDir, "mission.yaml"), mission);
  return missionDir;
}

describe("pack-cli validate", () => {
  it("accepts a valid authoring document mission", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root);
      const diags = validatePath(root);
      expect(diags).toEqual([]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("allows published mission without solution", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {}, { published: true });
      const diags = validatePath(root, { published: true });
      expect(diags).toEqual([]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects missing referenced files with diagnostic code", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root);
      rmSync(join(root, "missions", "m1", "brief.md"));
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "FILE_MISSING" && d.message.includes("brief.md"))).toBe(
        true,
      );
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects unsafe paths", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, { brief: "../evil.md" });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "UNSAFE_PATH")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects invalid scoring weights", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        scoring: {
          thinking: { citations: 40, root_cause: 50 },
          judgment: { decision: 100 },
          practical: { tests: 100 },
        },
      });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "INVALID_WEIGHTS")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects invalid citations", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        investigate: {
          required_citations: 1,
          max_citations: 2,
          accepted_citations: ["logs/missing.log:1"],
          root_causes: [
            { id: "a", text: "A", correct: true },
            { id: "b", text: "B", correct: false },
          ],
        },
      });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "INVALID_CITATION")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects unresolved placeholders", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root);
      writeFileSync(join(root, "missions", "m1", "brief.md"), "Hello {{entity}}", "utf8");
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "UNRESOLVED_PLACEHOLDER")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects unmet capabilities when sector packs are present", () => {
    const root = makeTemp();
    try {
      mkdirSync(join(root, "sectors", "banking"), { recursive: true });
      writeYaml(join(root, "sectors", "banking", "pack.yaml"), {
        id: "banking",
        type: "sector",
        version: "1.0.0",
        min_app_version: "0.1.0",
        dependencies: {},
        sector: "banking",
        provides: ["audit_trail"],
      });
      writeMissionFixture(root, { requires_capabilities: ["non_repeatable_write"] });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "UNMET_CAPABILITY")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects invalid diagnostic schema", () => {
    const root = makeTemp();
    try {
      mkdirSync(join(root, "spec"), { recursive: true });
      writeYaml(join(root, "spec", "pack.yaml"), {
        id: "sde.backend",
        type: "specialization",
        version: "1.0.0",
        min_app_version: "0.1.0",
        dependencies: {},
        specialization: "sde.backend",
        competencies: [{ id: "a" }],
        diagnostic: "diagnostic.yaml",
      });
      writeYaml(join(root, "spec", "diagnostic.yaml"), { questions: [] });
      const diags = validatePath(root);
      expect(
        diags.some((d) => d.code === "DIAGNOSTIC_INVALID" || d.code === "SCHEMA_INVALID"),
      ).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects unknown sub-skills", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        specialization: "analytics.data-analyst",
        requires_capabilities: [],
        skills: ["da.nope.skill"],
      });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "SKILL_UNKNOWN")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects sub-skills used before their prerequisites", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        specialization: "analytics.data-analyst",
        requires_capabilities: [],
        skills: ["da.sql.aggregate"],
      });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "SKILL_ORDER")).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("accepts sub-skills whose prerequisites are tagged together", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        specialization: "analytics.data-analyst",
        requires_capabilities: [],
        skills: ["da.sql.select", "da.sql.aggregate", "da.stats.center"],
      });
      const diags = validatePath(root);
      expect(diags.some((d) => d.code === "SKILL_UNKNOWN" || d.code === "SKILL_ORDER")).toBe(false);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects wrong root causes without a why_wrong explanation", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        specialization: "analytics.data-analyst",
        requires_capabilities: [],
        skills: ["da.sql.select", "da.stats.center"],
        investigate: {
          required_citations: 1,
          max_citations: 1,
          accepted_citations: ["logs/api.log:1"],
          root_causes: [
            { id: "a", text: "A", correct: true },
            { id: "b", text: "B", correct: false },
          ],
        },
        decide: {
          reason_required: true,
          options: [
            { id: "best", points: 100, text: "Best" },
            { id: "worse", points: 0, text: "Worse", why_wrong: "worse ignores the data" },
          ],
        },
      });
      writeFileSync(
        join(root, "missions", "m1", "hints.md"),
        "# Hints\n\n## Hint 1\nA\n\n## Hint 2\nB\n\n## Hint 3\nC\n",
        "utf8",
      );
      const diags = validatePath(root);
      expect(
        diags.some((d) => d.code === "SCHEMA_INVALID" && d.message.includes("why_wrong")),
      ).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects citations that point at an unwritten stub", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        specialization: "analytics.data-analyst",
        requires_capabilities: [],
        skills: ["da.sql.select", "da.stats.center"],
        evidence: ["src/service.py"],
        investigate: {
          required_citations: 1,
          max_citations: 1,
          accepted_citations: ["src/service.py:1"],
          root_causes: [
            { id: "a", text: "A", correct: true },
            { id: "b", text: "B", correct: false, why_wrong: "B is not A" },
          ],
        },
        decide: {
          reason_required: true,
          options: [
            { id: "best", points: 100, text: "Best" },
            { id: "worse", points: 0, text: "Worse", why_wrong: "worse ignores the data" },
          ],
        },
      });
      writeFileSync(
        join(root, "missions", "m1", "src", "service.py"),
        "raise NotImplementedError\n",
        "utf8",
      );
      const diags = validatePath(root);
      expect(diags.some((d) => d.message.includes("unwritten stub"))).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("rejects hints that do not have three levels", () => {
    const root = makeTemp();
    try {
      writeMissionFixture(root, {
        specialization: "analytics.data-analyst",
        requires_capabilities: [],
        skills: ["da.sql.select", "da.stats.center"],
        investigate: {
          required_citations: 1,
          max_citations: 1,
          accepted_citations: ["logs/api.log:1"],
          root_causes: [
            { id: "a", text: "A", correct: true },
            { id: "b", text: "B", correct: false, why_wrong: "B is not A" },
          ],
        },
        decide: {
          reason_required: true,
          options: [
            { id: "best", points: 100, text: "Best" },
            { id: "worse", points: 0, text: "Worse", why_wrong: "worse ignores the data" },
          ],
        },
      });
      writeFileSync(
        join(root, "missions", "m1", "hints.md"),
        "# Hints\n\n## Hint 1\nonly one\n",
        "utf8",
      );
      const diags = validatePath(root);
      expect(diags.some((d) => d.message.includes("three levels"))).toBe(true);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
});

describe("pack-cli catalog", () => {
  it("reads the catalog version from paths.yaml", () => {
    const root = makeTemp();
    try {
      writeYaml(join(root, "pack.yaml"), {
        id: "fixture.pack",
        type: "specialization",
        version: "1.0.0",
        min_app_version: "0.1.0",
        dependencies: {},
        specialization: "sde.backend",
        competencies: [{ id: "data-integrity" }],
        diagnostic: "diagnostic.yaml",
      });
      writeMissionFixture(root);
      writeYaml(join(root, "paths.yaml"), { catalog_version: 3, path_families: [] });
      const { catalog } = buildCatalog(root, "http://127.0.0.1:8765");
      expect(catalog.catalog_version).toBe(3);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("omits solutions from published archives", () => {
    const root = makeTemp();
    try {
      writeYaml(join(root, "pack.yaml"), {
        id: "fixture.pack",
        type: "specialization",
        version: "1.0.0",
        min_app_version: "0.1.0",
        dependencies: {},
        specialization: "sde.backend",
        competencies: [{ id: "data-integrity" }],
        diagnostic: "diagnostic.yaml",
      });
      writeMissionFixture(root);
      const { archives } = buildCatalog(root, "http://127.0.0.1:8765");
      expect(archives).toHaveLength(1);
      const text = archives[0].data.toString("utf8");
      expect(text).not.toContain("solution/src/service.py");
      expect(text).not.toContain("solution: solution");
      expect(text).toContain("starter: src");
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
});

describe("pack-cli verify", () => {
  it("verifies starter tutorial mission", async () => {
    const diags = await verifyPath(resolve(repoRoot, "starter-pack/missions/tutorial"));
    expect(diags).toEqual([]);
  }, 240_000);
});
