import { beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
}));

import {
  addTarget,
  answerDiagnostic,
  archiveTarget,
  exportBackup,
  exportDiagnostics,
  exportPassportHtml,
  fetchCatalog,
  getAttemptProgress,
  getDiagnostic,
  getMission,
  getMissionQueue,
  getPassport,
  getProfile,
  getRoleCatalog,
  getSetupOptions,
  importBundle,
  installPath,
  installSelectedPath,
  listMissions,
  listPacks,
  listTargets,
  loadLocalPacks,
  recordCheckResults,
  removePack,
  reorderTargets,
  restoreBackup,
  requestEvidence,
  resumeAttempt,
  runDeliveryProof,
  saveDraft,
  saveProfile,
  setActiveTarget,
  setPathSelection,
  startAttempt,
  submitStep,
  updatePack,
  updateTarget,
} from "../src/mission-api";

describe("mission API", () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it("lists, opens and loads mission versions", async () => {
    const summary = {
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
    } as const;
    invokeMock.mockResolvedValueOnce([summary]);
    await expect(listMissions()).resolves.toEqual([summary]);
    expect(invokeMock).toHaveBeenCalledWith("list_missions");

    invokeMock.mockResolvedValueOnce({ mission_key: summary.mission_key });
    await expect(getMission(summary.mission_key)).resolves.toEqual({
      mission_key: summary.mission_key,
    });
    expect(invokeMock).toHaveBeenCalledWith("get_mission", {
      missionKey: summary.mission_key,
    });

    invokeMock.mockResolvedValueOnce([summary]);
    await expect(loadLocalPacks("../assemble-packs")).resolves.toEqual([summary]);
    expect(invokeMock).toHaveBeenCalledWith("load_local_packs", {
      path: "../assemble-packs",
    });
  });

  it("starts and resumes an exact mission version", async () => {
    invokeMock.mockResolvedValueOnce({ id: "attempt-1" });
    await expect(startAttempt("fixture.shared|1.0.0|")).resolves.toEqual({ id: "attempt-1" });
    expect(invokeMock).toHaveBeenCalledWith("start_attempt", {
      missionKey: "fixture.shared|1.0.0|",
    });

    invokeMock.mockResolvedValueOnce(null);
    await expect(resumeAttempt("fixture.shared|1.0.0|")).resolves.toBeNull();
    expect(invokeMock).toHaveBeenCalledWith("resume_attempt", {
      missionKey: "fixture.shared|1.0.0|",
    });
  });

  it("keeps attempt-bound commands keyed by attempt id", async () => {
    const checks = [{ test_id: "retry-single-write", passed: true, output: "ok" }] as const;
    invokeMock.mockResolvedValue(null);

    await getAttemptProgress("attempt-1");
    expect(invokeMock).toHaveBeenLastCalledWith("get_attempt_progress", {
      attemptId: "attempt-1",
    });
    const evidence = { path: "logs/gateway.log", content: "gateway line" };
    invokeMock.mockResolvedValueOnce(evidence);
    await expect(requestEvidence("attempt-1", "gateway-log")).resolves.toEqual(evidence);
    expect(invokeMock).toHaveBeenLastCalledWith("request_evidence", {
      attemptId: "attempt-1",
      evidenceId: "gateway-log",
    });
    await saveDraft("attempt-1", "build", { code: "pass" });
    expect(invokeMock).toHaveBeenLastCalledWith("save_draft", {
      attemptId: "attempt-1",
      step: "build",
      payload: { code: "pass" },
    });
    await recordCheckResults("attempt-1", [...checks]);
    expect(invokeMock).toHaveBeenLastCalledWith("record_check_results", {
      attemptId: "attempt-1",
      checks: [...checks],
    });
    await submitStep("attempt-1", "build", { code: "pass" });
    expect(invokeMock).toHaveBeenLastCalledWith("submit_step", {
      attemptId: "attempt-1",
      step: "build",
      payload: { code: "pass" },
    });
  });
});

describe("delivery API", () => {
  const catalog = {
    catalogVersion: 7,
    packs: [
      {
        id: "fixture.pack",
        packType: "specialization",
        version: "1.0.0",
        minAppVersion: "0.1.0",
        dependencies: {},
        url: "fixture://pack",
        sha256: "abc123",
        sizeBytes: 1024,
      },
    ],
  } as const;
  const installReport = {
    catalogVersion: 7,
    installedPackIds: ["fixture.pack"],
    missionKeys: ["fixture.mission|1.0.0|"],
    deferredPackIds: [],
    activated: true,
  } as const;
  const removalReport = {
    packId: "fixture.pack",
    dependentPackIds: [],
    progressRetained: true,
  } as const;
  const installedPacks = [
    {
      packId: "fixture.pack",
      packType: "specialization",
      version: "1.0.0",
      sha256: "abc123",
      state: "active",
      installedAt: 1,
    },
  ] as const;
  const proofReport = {
    catalogVersion: 7,
    installedPackIds: ["fixture.pack"],
    missionKeys: ["fixture.mission|1.0.0|"],
    rootPack: "fixture.pack",
    band: "entry",
    sectors: [],
  } as const;

  beforeEach(() => {
    invokeMock.mockReset();
  });

  it("fetches the catalog without arguments", async () => {
    invokeMock.mockResolvedValueOnce(catalog);
    await expect(fetchCatalog()).resolves.toEqual(catalog);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("fetch_catalog");
  });

  it("installs the configured path without arguments", async () => {
    invokeMock.mockResolvedValueOnce(installReport);
    await expect(installPath()).resolves.toEqual(installReport);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("install_path");
  });

  it("updates one pack by camelCase id argument", async () => {
    invokeMock.mockResolvedValueOnce(installReport);
    await expect(updatePack("fixture.pack")).resolves.toEqual(installReport);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("update_pack", { packId: "fixture.pack" });
  });

  it("removes one pack with the Rust confirm flag", async () => {
    invokeMock.mockResolvedValueOnce(removalReport);
    await expect(removePack("fixture.pack", true)).resolves.toEqual(removalReport);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("remove_pack", {
      packId: "fixture.pack",
      confirmed: true,
    });
  });

  it("imports an offline bundle by camelCase path argument", async () => {
    invokeMock.mockResolvedValueOnce(installReport);
    await expect(importBundle("../assemble-packs/.test-release")).resolves.toEqual(installReport);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("import_bundle", {
      path: "../assemble-packs/.test-release",
    });
  });

  it("lists installed packs without arguments", async () => {
    invokeMock.mockResolvedValueOnce(installedPacks);
    await expect(listPacks()).resolves.toEqual(installedPacks);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("list_packs");
  });

  it("runs the delivery proof without arguments", async () => {
    invokeMock.mockResolvedValueOnce(proofReport);
    await expect(runDeliveryProof()).resolves.toEqual(proofReport);
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith("run_delivery_proof");
  });

  it("loads setup options and saves selected paths", async () => {
    const setup = {
      families: [],
      sectors: [],
      maxSectors: 2,
      neutralPackId: null,
      selection: null,
      downloadSizeBytes: 0,
      limitedCoverage: [],
    };
    invokeMock.mockResolvedValueOnce(setup);
    await expect(getSetupOptions()).resolves.toEqual(setup);
    expect(invokeMock).toHaveBeenCalledWith("get_setup_options");

    const input = {
      familyId: "path.fixture",
      domainId: "domain.fixture",
      specializationId: "sde.backend",
      experienceBand: "entry",
      primarySector: "sector-a",
      secondarySector: null,
    };
    invokeMock.mockResolvedValueOnce(setup);
    await expect(setPathSelection(input)).resolves.toEqual(setup);
    expect(invokeMock).toHaveBeenCalledWith("set_path_selection", {
      input: {
        familyId: "path.fixture",
        domainId: "domain.fixture",
        specializationId: "sde.backend",
        experienceBand: "entry",
        primarySector: "sector-a",
        secondarySector: null,
      },
    });
  });

  it("installs the selected path and reads the mission queue", async () => {
    invokeMock.mockResolvedValueOnce(installReport);
    await expect(installSelectedPath()).resolves.toEqual(installReport);
    expect(invokeMock).toHaveBeenCalledWith("install_selected_path");

    const queue = [
      {
        mission_key: "fixture.shared|1.0.0|sector-a",
        mission_id: "fixture.shared",
        mission_version: "1.0.0",
        pack_id: "fixture.spec",
        pack_version: "1.2.0",
        title: "Queued scenario",
        sector_id: "sector-a",
        specialization_id: "sde.backend",
        experience_band: "entry",
        kind: "standard",
        sequence: 1,
        origin: "installed",
      },
    ];
    invokeMock.mockResolvedValueOnce(queue);
    await expect(getMissionQueue()).resolves.toEqual(queue);
    expect(invokeMock).toHaveBeenCalledWith("get_mission_queue");
  });

  it("loads diagnostics and saves answers by question and option", async () => {
    const diagnostic = {
      specializationId: "sde.backend",
      questions: [
        {
          id: "q1",
          prompt: "Question?",
          competency: "diagnosis",
          options: [{ id: "a", text: "Answer" }],
          answer: null,
        },
      ],
    };
    invokeMock.mockResolvedValueOnce(diagnostic);
    await expect(getDiagnostic()).resolves.toEqual(diagnostic);
    expect(invokeMock).toHaveBeenCalledWith("get_diagnostic");

    invokeMock.mockResolvedValueOnce(diagnostic);
    await expect(answerDiagnostic("q1", "a")).resolves.toEqual(diagnostic);
    expect(invokeMock).toHaveBeenCalledWith("answer_diagnostic", {
      questionId: "q1",
      optionId: "a",
    });
  });

  it("wraps Phase 8 passport, backup and diagnostics commands", async () => {
    const passport = { profile: "Local Learner", attempts: [] };
    invokeMock.mockResolvedValueOnce(passport);
    await expect(getPassport()).resolves.toEqual(passport);
    expect(invokeMock).toHaveBeenCalledWith("get_passport");

    invokeMock.mockResolvedValueOnce("<html></html>");
    await expect(exportPassportHtml()).resolves.toBe("<html></html>");
    expect(invokeMock).toHaveBeenCalledWith("export_passport_html");

    invokeMock.mockResolvedValueOnce('{"format":"assemble.backup"}');
    await expect(exportBackup()).resolves.toContain("assemble.backup");
    expect(invokeMock).toHaveBeenCalledWith("export_backup");

    const summary = { restoredPacks: 1, selectedPath: true, profileCount: 1 };
    invokeMock.mockResolvedValueOnce(summary);
    await expect(restoreBackup("payload")).resolves.toEqual(summary);
    expect(invokeMock).toHaveBeenCalledWith("restore_backup", { payload: "payload" });

    invokeMock.mockResolvedValueOnce('{"format":"assemble.diagnostics"}');
    await expect(exportDiagnostics(["token=secret"])).resolves.toContain("assemble.diagnostics");
    expect(invokeMock).toHaveBeenCalledWith("export_diagnostics", {
      errors: ["token=secret"],
    });
  });
});

describe("learner setup API", () => {
  const profileInput = {
    displayName: "Maya",
    status: "graduate" as const,
    avatarColor: "teal" as const,
    weeklyHours: 6,
  };
  const targetInput = {
    specializationId: "fixture.role",
    experienceBand: "entry",
    primarySector: "fixture.sector-a",
    secondarySector: null,
    targetDate: null,
  };
  const target = {
    id: "target-1",
    profileId: "profile-1",
    ...targetInput,
    position: 0,
    createdAt: "2026-11-30T00:00:00Z",
    archivedAt: null,
    active: true,
  };

  beforeEach(() => {
    invokeMock.mockReset();
  });

  it("loads the profile and role catalog offline", async () => {
    invokeMock.mockResolvedValueOnce(null);
    await expect(getProfile()).resolves.toBeNull();
    expect(invokeMock).toHaveBeenCalledWith("get_profile");

    const catalog = { families: [], specializations: [], sectors: [] };
    invokeMock.mockResolvedValueOnce(catalog);
    await expect(getRoleCatalog()).resolves.toEqual(catalog);
    expect(invokeMock).toHaveBeenCalledWith("get_role_catalog");
  });

  it("saves the profile with nested input", async () => {
    invokeMock.mockResolvedValueOnce({ id: "profile-1", ...profileInput });
    await expect(saveProfile(profileInput)).resolves.toEqual({
      id: "profile-1",
      ...profileInput,
    });
    expect(invokeMock).toHaveBeenCalledWith("save_profile", { input: profileInput });
  });

  it("lists targets and adds one with nested input", async () => {
    invokeMock.mockResolvedValueOnce([target]);
    await expect(listTargets()).resolves.toEqual([target]);
    expect(invokeMock).toHaveBeenCalledWith("list_targets");

    invokeMock.mockResolvedValueOnce(target);
    await expect(addTarget(targetInput)).resolves.toEqual(target);
    expect(invokeMock).toHaveBeenCalledWith("add_target", { input: targetInput });
  });

  it("updates, archives, reorders and activates targets by id", async () => {
    invokeMock.mockResolvedValueOnce(target);
    await expect(updateTarget("target-1", targetInput)).resolves.toEqual(target);
    expect(invokeMock).toHaveBeenCalledWith("update_target", {
      id: "target-1",
      input: targetInput,
    });

    invokeMock.mockResolvedValueOnce(undefined);
    await expect(archiveTarget("target-1")).resolves.toBeUndefined();
    expect(invokeMock).toHaveBeenCalledWith("archive_target", { id: "target-1" });

    invokeMock.mockResolvedValueOnce([target]);
    await expect(reorderTargets(["target-1", "target-2"])).resolves.toEqual([target]);
    expect(invokeMock).toHaveBeenCalledWith("reorder_targets", {
      ids: ["target-1", "target-2"],
    });

    invokeMock.mockResolvedValueOnce(undefined);
    await expect(setActiveTarget("target-2")).resolves.toBeUndefined();
    expect(invokeMock).toHaveBeenCalledWith("set_active_target", { id: "target-2" });
  });
});
