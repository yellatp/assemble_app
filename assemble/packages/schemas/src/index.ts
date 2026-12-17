export const SCHEMA_FILES = {
  pack: "json/pack.schema.json",
  mission: "json/mission.schema.json",
  appConfig: "json/app-config.schema.json",
  diagnostic: "json/diagnostic.schema.json",
  catalog: "json/catalog.schema.json",
} as const;

export type PackType = "foundation" | "domain" | "specialization" | "sector" | "bridge" | "starter";

export type PackManifest = {
  id: string;
  type: PackType;
  version: string;
  min_app_version: string;
  dependencies: Record<string, string>;
  display_name?: string;
  neutral?: boolean;
  sector?: string;
  specialization?: string;
  provides?: string[];
  vocabulary?: Record<string, string>;
  datasets?: string[];
  constraints?: string[];
  competencies?: Array<{ id: string; core?: boolean }>;
  diagnostic?: string;
  review?: { status?: string; expert?: string | null; date?: string | null };
};

export type EvidenceRequest = {
  id: string;
  label: string;
  file: string;
};

export type RootCause = {
  id: string;
  text: string;
  correct: boolean;
  why_right?: string;
  why_wrong?: string;
};

export type DecisionOption = {
  id: string;
  points: number;
  text: string;
  why_right?: string;
  why_wrong?: string;
};

export type RuntimeKind = "python" | "sql" | "document";

export type TestSpec = {
  id: string;
  name?: string;
  file: string;
  critical: boolean;
};

export type DataFileSpec = {
  id: string;
  file: string;
};

export type InvestigateSpec = {
  required_citations: number;
  max_citations: number;
  accepted_citations: string[];
  root_causes: RootCause[];
};

export type DecideSpec = {
  reason_required: boolean;
  options: DecisionOption[];
};

export type BuildSpec = {
  runtime: RuntimeKind;
  starter: string;
  solution?: string;
  time_limit_seconds: number;
  data?: DataFileSpec[];
  tests: TestSpec[];
};

export type DefendSpec = {
  questions: string[];
  checklist: string[];
};

export type ReflectSpec = {
  report_prompt: string;
  checklist: string[];
};

export type ScoringSpec = {
  thinking: {
    citations: number;
    root_cause: number;
  };
  judgment: {
    decision: number;
  };
  practical: {
    tests: number;
  };
};

export type ExperienceBand = "foundation" | "entry" | "practitioner" | "advanced";

export type MissionDocument = {
  id: string;
  version: string;
  kind: "standard" | "transfer" | "capstone" | "bridge" | "starter";
  experience_band: ExperienceBand;
  sequence: number;
  requires_sectors: string[];
  specialization: string;
  requires_capabilities: string[];
  competencies: string[];
  skills?: string[];
  title: string;
  brief: string;
  reference_answer: string;
  hints: string;
  evidence: string[];
  evidence_on_request: EvidenceRequest[];
  investigate: InvestigateSpec;
  decide: DecideSpec;
  build: BuildSpec;
  defend: DefendSpec;
  reflect: ReflectSpec;
  scoring: ScoringSpec;
};

export type MissionStep =
  "brief" | "investigate" | "decide" | "build" | "verify" | "defend" | "reflect";

export type AppConfig = {
  name: string;
  bundleIdentifier: string;
  maxSectors: number;
  catalogUrl: string;
  catalogPublicKey: string;
  fixedInstall: {
    rootPack: string;
    band: string;
    sectors: string[];
  };
};

export type PassportView = {
  profile: string;
  selectedPath: {
    profileId: string;
    familyId: string;
    domainId: string;
    specializationId: string;
    experienceBand: string;
    primarySector: string | null;
    secondarySector: string | null;
    rootPack: string;
    active: boolean;
  } | null;
  installedPacks: Array<{
    packId: string;
    type: string;
    version: string;
    sha256: string;
    state: string;
    installedAt: number;
  }>;
  attempts: Array<{
    attempt: {
      id: string;
      profileId: string;
      missionId: string;
      missionVersion: string;
      packVersion: string;
      sectorId: string | null;
      step: string;
      hintsUsed: number;
      assisted: boolean;
      startedAt: number;
      updatedAt: number;
      completed: boolean;
    };
    submissions: Array<{
      step: string;
      payload: unknown;
      isScored: boolean;
      createdAt: number;
    }>;
    scores: Array<{ dimension: string; value: number; selfReviewed: boolean }>;
    summary: {
      thinking: number;
      judgment: number;
      practical: number;
      critical_passed: boolean;
      passed: boolean;
    } | null;
    checks: Array<{ test_id: string; passed: boolean; output: string }>;
  }>;
  totalHintsUsed: number;
  selfReviewedCheckpoints: number;
};

export type RestoreSummary = {
  restoredPacks: number;
  selectedPath: boolean;
  profileCount: number;
};

export type DiagnosticOption = {
  id: string;
  text: string;
};

export type DiagnosticQuestion = {
  id: string;
  prompt: string;
  competency: string;
  options: DiagnosticOption[];
  correct_option: string;
};

export type DiagnosticDocument = {
  questions: DiagnosticQuestion[];
};

export type CatalogPack = {
  id: string;
  type: PackType;
  version: string;
  min_app_version: string;
  dependencies: Record<string, string>;
  display_name?: string;
  neutral?: boolean;
  provides?: string[];
  url: string;
  sha256: string;
  size_bytes: number;
};

export type CatalogDomain = {
  id: string;
  display_name: string;
  pack_id: string;
};

export type CatalogSpecialization = {
  id: string;
  display_name: string;
  pack_id: string;
  domain_ids: string[];
  bands: ExperienceBand[];
  required_capabilities: string[];
};

export type CatalogPathFamily = {
  id: string;
  display_name: string;
  availability: "available" | "coming_later";
  domains: CatalogDomain[];
  specializations: CatalogSpecialization[];
};

export type Catalog = {
  catalog_version: number;
  packs: CatalogPack[];
  path_families?: CatalogPathFamily[];
};
