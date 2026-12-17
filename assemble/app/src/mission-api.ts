import { invoke } from "@tauri-apps/api/core";
import type { PassportView, RestoreSummary } from "@assemble/schemas";

export type { PassportView, RestoreSummary };

export type BundleFile = {
  path: string;
  content: string;
};

export type CheckResult = {
  test_id: string;
  passed: boolean;
  output: string;
};

export type MissionScores = {
  thinking: number;
  judgment: number;
  practical: number;
  critical_passed: boolean;
  passed: boolean;
};

export type RubricAssessment = {
  met: string[];
  missed: string[];
  feedback: string;
};

export type Attempt = {
  id: string;
  profile_id: string;
  mission_id: string;
  mission_version: string;
  pack_version: string;
  sector_id: string | null;
  step: string;
  hints_used: number;
  started_at: number;
  updated_at: number;
  completed: boolean;
  specialization_id: string | null;
  experience_band: string | null;
  completed_at: string | null;
  assisted: boolean;
};

export type SubmissionRecord = {
  step: string;
  payload: unknown;
  is_scored: boolean;
  created_at: number;
};

export type AttemptProgress = {
  attempt: Attempt;
  drafts: Record<string, unknown>;
  submissions: Record<string, SubmissionRecord>;
  checks: CheckResult[];
  scores: MissionScores | null;
  reveals: Record<string, unknown>;
};

export type MissionOrigin = "bundled" | "local" | "installed";

export type MissionSummary = {
  mission_key: string;
  mission_id: string;
  mission_version: string;
  pack_id: string;
  pack_version: string;
  title: string;
  sector_id: string | null;
  specialization_id: string;
  experience_band: string;
  kind: string;
  sequence: number;
  origin: MissionOrigin;
};

export type EvidenceFileView = {
  path: string;
  content: string;
};

export type EvidenceRequestView = {
  id: string;
  label: string;
};

export type ChoiceView = {
  id: string;
  text: string;
};

export type TestView = {
  id: string;
  name?: string;
  source: string;
  critical: boolean;
};

export type DataFileView = {
  id: string;
  path: string;
  kind: string;
  content: string;
};

export type MissionView = {
  mission_key: string;
  mission_id: string;
  mission_version: string;
  pack_id: string;
  pack_version: string;
  sector_id: string | null;
  id: string;
  title: string;
  brief: string;
  steps: string[];
  evidence: EvidenceFileView[];
  requestable_evidence: EvidenceRequestView[];
  investigate: {
    required_citations: number;
    max_citations: number;
    root_causes: ChoiceView[];
  };
  decide: {
    reason_required: boolean;
    options: ChoiceView[];
  };
  build: {
    runtime: string;
    starter_files: BundleFile[];
    data_files: DataFileView[];
    time_limit_seconds: number;
    tests: TestView[];
  };
  defend: {
    questions: string[];
    checklist: string[];
  };
  reflect: {
    report_prompt: string;
    checklist: string[];
  };
};

export type StepResult = {
  step: string;
  scored: boolean;
  reveal: unknown;
  progress: AttemptProgress;
  scores: MissionScores | null;
};

export type StarterProof = {
  mission_id: string;
  mission_version: string;
  pack_version: string;
  checks: string[];
  scores: MissionScores;
};

export type CatalogPackView = {
  id: string;
  packType: string;
  version: string;
  minAppVersion: string;
  dependencies: Record<string, string>;
  url: string;
  sha256: string;
  sizeBytes: number;
};

export type CatalogView = {
  catalogVersion: number;
  packs: CatalogPackView[];
};

export type InstalledPackView = {
  packId: string;
  packType: string;
  version: string;
  sha256: string;
  state: string;
  installedAt: number;
};

export type InstallReport = {
  catalogVersion: number;
  installedPackIds: string[];
  missionKeys: string[];
  deferredPackIds: string[];
  activated: boolean;
};

export type RemovalReport = {
  packId: string;
  dependentPackIds: string[];
  progressRetained: boolean;
};

export type DeliveryReport = InstallReport | RemovalReport;

export type DeliveryProofReport = {
  catalogVersion: number;
  installedPackIds: string[];
  missionKeys: string[];
  rootPack: string;
  band: string;
  sectors: string[];
};

export type SetupOptionView = {
  id: string;
  displayName: string;
  packId: string | null;
};

export type SetupSpecializationView = {
  id: string;
  displayName: string;
  packId: string;
  domainIds: string[];
  bands: string[];
};

export type SetupFamilyView = {
  id: string;
  displayName: string;
  available: boolean;
  domains: SetupOptionView[];
  specializations: SetupSpecializationView[];
};

export type SectorOptionView = {
  id: string;
  displayName: string;
};

export type PathSelectionView = {
  familyId: string;
  domainId: string;
  specializationId: string;
  experienceBand: string;
  primarySector: string | null;
  secondarySector: string | null;
  packIds: string[];
};

export type SetupView = {
  families: SetupFamilyView[];
  sectors: SectorOptionView[];
  maxSectors: number;
  neutralPackId: string | null;
  selection: PathSelectionView | null;
  downloadSizeBytes: number;
  limitedCoverage: string[];
};

export type SelectionInput = {
  familyId: string;
  domainId: string;
  specializationId: string;
  experienceBand: string;
  primarySector: string | null;
  secondarySector: string | null;
};

export type DiagnosticOptionView = {
  id: string;
  text: string;
};

export type DiagnosticQuestionView = {
  id: string;
  prompt: string;
  competency: string;
  options: DiagnosticOptionView[];
  answer: string | null;
};

export type DiagnosticView = {
  specializationId: string;
  questions: DiagnosticQuestionView[];
};

export type ProfileStatus = "student" | "graduate" | "career_switcher" | "professional";

export type AvatarColor = "orange" | "teal" | "yellow" | "navy";

export type ProfileView = {
  id: string;
  displayName: string;
  status: ProfileStatus;
  avatarColor: AvatarColor;
  weeklyHours: number;
  createdAt: string;
  updatedAt: string | null;
};

export type ProfileInput = {
  displayName: string;
  status: ProfileStatus;
  avatarColor: AvatarColor;
  weeklyHours: number;
};

export type RoleSkillView = {
  id: string;
  label: string;
  weight: number;
};

export type RoleSpecializationView = {
  id: string;
  familyId: string;
  title: string;
  available: boolean;
  bands: string[];
  sectorsWithMissions: string[];
  skills: RoleSkillView[];
};

export type RoleFamilyView = {
  id: string;
  title: string;
  available: boolean;
};

export type RoleSectorView = {
  id: string;
  title: string;
  available: boolean;
};

export type RoleCatalogView = {
  families: RoleFamilyView[];
  specializations: RoleSpecializationView[];
  sectors: RoleSectorView[];
};

export type TargetView = {
  id: string;
  profileId: string;
  specializationId: string;
  experienceBand: string;
  primarySector: string | null;
  secondarySector: string | null;
  targetDate: string | null;
  position: number;
  createdAt: string;
  archivedAt: string | null;
  active: boolean;
};

export type TargetInput = {
  specializationId: string;
  experienceBand: string;
  primarySector: string | null;
  secondarySector: string | null;
  targetDate: string | null;
};

export function listMissions(): Promise<MissionSummary[]> {
  return invoke<MissionSummary[]>("list_missions");
}

export function getMission(missionKey: string): Promise<MissionView> {
  return invoke<MissionView>("get_mission", { missionKey });
}

export function loadLocalPacks(path: string): Promise<MissionSummary[]> {
  return invoke<MissionSummary[]>("load_local_packs", { path });
}

export function getStarterMission(): Promise<MissionView> {
  return invoke<MissionView>("get_starter_mission");
}

export function getStartupRecovery(): Promise<string[]> {
  return invoke<string[]>("get_startup_recovery");
}

export function runStarterProof(): Promise<StarterProof> {
  return invoke<StarterProof>("run_starter_proof");
}

export function startAttempt(missionKey: string): Promise<Attempt> {
  return invoke<Attempt>("start_attempt", { missionKey });
}

export function resumeAttempt(missionKey: string): Promise<AttemptProgress | null> {
  return invoke<AttemptProgress | null>("resume_attempt", { missionKey });
}

export function getAttemptProgress(attemptId: string): Promise<AttemptProgress> {
  return invoke<AttemptProgress>("get_attempt_progress", { attemptId });
}

export function assessText(attemptId: string, step: string): Promise<RubricAssessment | null> {
  return invoke<RubricAssessment | null>("assess_text", { attemptId, step });
}

export function requestEvidence(attemptId: string, evidenceId: string): Promise<EvidenceFileView> {
  return invoke<EvidenceFileView>("request_evidence", { attemptId, evidenceId });
}

export function requestHint(attemptId: string): Promise<string> {
  return invoke<string>("request_hint", { attemptId });
}

export function saveDraft(attemptId: string, step: string, payload: unknown): Promise<void> {
  return invoke<void>("save_draft", { attemptId, step, payload });
}

export function recordCheckResults(attemptId: string, checks: CheckResult[]): Promise<void> {
  return invoke<void>("record_check_results", { attemptId, checks });
}

export function submitStep(attemptId: string, step: string, payload: unknown): Promise<StepResult> {
  return invoke<StepResult>("submit_step", { attemptId, step, payload });
}

export function fetchCatalog(): Promise<CatalogView> {
  return invoke<CatalogView>("fetch_catalog");
}

export function installPath(): Promise<InstallReport> {
  return invoke<InstallReport>("install_path");
}

export function updatePack(packId: string): Promise<InstallReport> {
  return invoke<InstallReport>("update_pack", { packId });
}

export function removePack(packId: string, confirm: boolean): Promise<RemovalReport> {
  return invoke<RemovalReport>("remove_pack", { packId, confirmed: confirm });
}

export function importBundle(path: string): Promise<InstallReport> {
  return invoke<InstallReport>("import_bundle", { path });
}

export function listPacks(): Promise<InstalledPackView[]> {
  return invoke<InstalledPackView[]>("list_packs");
}

export function runDeliveryProof(): Promise<DeliveryProofReport> {
  return invoke<DeliveryProofReport>("run_delivery_proof");
}

export function getSetupOptions(): Promise<SetupView> {
  return invoke<SetupView>("get_setup_options");
}

export function setPathSelection(input: SelectionInput): Promise<SetupView> {
  return invoke<SetupView>("set_path_selection", {
    input: {
      familyId: input.familyId,
      domainId: input.domainId,
      specializationId: input.specializationId,
      experienceBand: input.experienceBand,
      primarySector: input.primarySector,
      secondarySector: input.secondarySector,
    },
  });
}

export function installSelectedPath(): Promise<InstallReport> {
  return invoke<InstallReport>("install_selected_path");
}

export function installTarget(input: {
  specializationId: string;
  primarySector: string | null;
  secondarySector: string | null;
}): Promise<InstallReport> {
  return invoke<InstallReport>("install_target", {
    input: {
      specializationId: input.specializationId,
      primarySector: input.primarySector,
      secondarySector: input.secondarySector,
    },
  });
}

export function installBundled(): Promise<InstallReport> {
  return invoke<InstallReport>("install_bundled");
}

export function getDiagnostic(): Promise<DiagnosticView> {
  return invoke<DiagnosticView>("get_diagnostic");
}

export function answerDiagnostic(questionId: string, optionId: string): Promise<DiagnosticView> {
  return invoke<DiagnosticView>("answer_diagnostic", { questionId, optionId });
}

export function getMissionQueue(): Promise<MissionSummary[]> {
  return invoke<MissionSummary[]>("get_mission_queue");
}

export function getPassport(): Promise<PassportView> {
  return invoke<PassportView>("get_passport");
}

export function exportPassportHtml(): Promise<string> {
  return invoke<string>("export_passport_html");
}

export function exportBackup(): Promise<string> {
  return invoke<string>("export_backup");
}

export function restoreBackup(payload: string): Promise<RestoreSummary> {
  return invoke<RestoreSummary>("restore_backup", { payload });
}

export function exportDiagnostics(errors: string[]): Promise<string> {
  return invoke<string>("export_diagnostics", { errors });
}

export function getProfile(): Promise<ProfileView | null> {
  return invoke<ProfileView | null>("get_profile");
}

export function resetProfile(): Promise<void> {
  return invoke<void>("reset_profile");
}

export function saveProfile(input: ProfileInput): Promise<ProfileView> {
  return invoke<ProfileView>("save_profile", {
    input: {
      displayName: input.displayName,
      status: input.status,
      avatarColor: input.avatarColor,
      weeklyHours: input.weeklyHours,
    },
  });
}

export type SkillStatus = "not_started" | "practised" | "demonstrated";

export type SkillProgressView = {
  specializationId: string;
  skills: Array<{
    id: string;
    label: string;
    status: SkillStatus;
    followUp: string | null;
  }>;
  recommendedMissionId: string | null;
  recommendedMissionTitle: string | null;
};

export function getRoleCatalog(): Promise<RoleCatalogView> {
  return invoke<RoleCatalogView>("get_role_catalog");
}

export function getSkillProgress(): Promise<SkillProgressView[]> {
  return invoke<SkillProgressView[]>("get_skill_progress");
}

export function listTargets(): Promise<TargetView[]> {
  return invoke<TargetView[]>("list_targets");
}

export function addTarget(input: TargetInput): Promise<TargetView> {
  return invoke<TargetView>("add_target", {
    input: {
      specializationId: input.specializationId,
      experienceBand: input.experienceBand,
      primarySector: input.primarySector,
      secondarySector: input.secondarySector,
      targetDate: input.targetDate,
    },
  });
}

export function updateTarget(id: string, input: TargetInput): Promise<TargetView> {
  return invoke<TargetView>("update_target", {
    id,
    input: {
      specializationId: input.specializationId,
      experienceBand: input.experienceBand,
      primarySector: input.primarySector,
      secondarySector: input.secondarySector,
      targetDate: input.targetDate,
    },
  });
}

export function archiveTarget(id: string): Promise<void> {
  return invoke<void>("archive_target", { id });
}

export function reorderTargets(ids: string[]): Promise<TargetView[]> {
  return invoke<TargetView[]>("reorder_targets", { ids });
}

export function setActiveTarget(id: string): Promise<void> {
  return invoke<void>("set_active_target", { id });
}
