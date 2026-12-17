import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { existsSync, readFileSync } from "node:fs";
import { diagnostic, type PackDiagnostic } from "./diagnostics.ts";
import {
  assertDirExists,
  assertFileExists,
  collectNamedFiles,
  readYamlFile,
  resolveSafePath,
} from "./fs-utils.ts";
import { loadValidators, schemaErrors } from "./schema.ts";

export type ValidateOptions = {
  published?: boolean;
};

type PackDoc = Record<string, unknown>;
type MissionDoc = Record<string, unknown>;
type DiagnosticDoc = {
  questions?: Array<{ options?: Array<{ id?: string }>; correct_option?: string }>;
};
type MissionBuild = {
  runtime?: string;
  starter?: string;
  solution?: string;
  data?: Array<{ id?: string; file?: string }>;
  tests?: Array<{ id?: string; name?: string; file?: string; critical?: boolean }>;
};
type MissionInvestigate = {
  required_citations?: number;
  max_citations?: number;
  accepted_citations?: string[];
};
type Vocabulary = Record<string, string>;

type SubSkillSpec = {
  id?: string;
  label?: string;
  objective?: string;
  prerequisites?: string[];
};
type TopSkillSpec = {
  id?: string;
  label?: string;
  sub_skills?: SubSkillSpec[];
};
type SkillMapDocument = {
  specialization_id?: string;
  skills?: TopSkillSpec[];
};

type SkillMaps = Map<string, Map<string, string[]>>;

const here = dirname(fileURLToPath(import.meta.url));
const rolesDir = resolve(here, "../../../starter-pack/roles");

export function validatePath(target: string, options: ValidateOptions = {}): PackDiagnostic[] {
  const diagnostics: PackDiagnostic[] = [];
  const validators = loadValidators();
  const packFiles = collectNamedFiles(target, "pack.yaml");
  const missionFiles = collectNamedFiles(target, "mission.yaml");
  const diagFiles = collectNamedFiles(target, "diagnostic.yaml");

  if (packFiles.length === 0 && missionFiles.length === 0) {
    diagnostics.push(
      diagnostic("FILE_MISSING", "No pack.yaml or mission.yaml found", { file: target }),
    );
    return diagnostics;
  }

  const packs: Array<{ file: string; dir: string; doc: PackDoc }> = [];
  for (const file of packFiles) {
    const { value, diagnostics: parseDiags } = readYamlFile(file);
    diagnostics.push(...parseDiags);
    if (!value || typeof value !== "object") continue;
    diagnostics.push(...schemaErrors(validators.pack, value, file));
    packs.push({ file, dir: dirname(file), doc: value as PackDoc });
  }

  const providedCapabilities = new Set<string>();
  const sectorVocabularies: Vocabulary[] = [];
  for (const pack of packs) {
    const type = String(pack.doc.type ?? "");
    const provides = Array.isArray(pack.doc.provides) ? pack.doc.provides : [];
    for (const cap of provides) if (typeof cap === "string") providedCapabilities.add(cap);
    if (type === "sector") {
      if (typeof pack.doc.sector !== "string")
        diagnostics.push(
          diagnostic("SCHEMA_INVALID", "Sector pack missing sector field", {
            file: pack.file,
            path: "/sector",
          }),
        );
      const vocabulary = pack.doc.vocabulary;
      if (vocabulary && typeof vocabulary === "object" && !Array.isArray(vocabulary)) {
        const entries = Object.entries(vocabulary as Record<string, unknown>).filter(
          (entry): entry is [string, string] => typeof entry[1] === "string",
        );
        sectorVocabularies.push(Object.fromEntries(entries));
      }
    }
    if (type === "specialization") {
      if (typeof pack.doc.specialization !== "string")
        diagnostics.push(
          diagnostic("SCHEMA_INVALID", "Specialization pack missing specialization field", {
            file: pack.file,
            path: "/specialization",
          }),
        );
      const diagRef = pack.doc.diagnostic;
      if (typeof diagRef === "string") {
        const resolved = resolveSafePath(pack.dir, diagRef, pack.file, "/diagnostic");
        if (typeof resolved === "string") {
          const missing = assertFileExists(resolved, diagRef, pack.file, "/diagnostic");
          if (missing) diagnostics.push(missing);
        } else diagnostics.push(resolved);
      }
    }
    validatePackDatasets(pack, diagnostics);
  }

  for (const file of diagFiles) {
    const { value, diagnostics: parseDiags } = readYamlFile(file);
    diagnostics.push(...parseDiags);
    if (!value || typeof value !== "object") continue;
    const errs = schemaErrors(validators.diagnostic, value, file);
    for (const err of errs)
      diagnostics.push({
        ...err,
        code: err.code === "SCHEMA_INVALID" ? "DIAGNOSTIC_INVALID" : err.code,
      });
    validateDiagnosticSemantics(value as DiagnosticDoc, file, diagnostics);
  }

  const skillMaps = loadSkillMaps(diagnostics);
  for (const file of missionFiles) {
    const { value, diagnostics: parseDiags } = readYamlFile(file);
    diagnostics.push(...parseDiags);
    if (!value || typeof value !== "object") continue;
    diagnostics.push(...schemaErrors(validators.mission, value, file));
    validateMission(
      value as MissionDoc,
      file,
      dirname(file),
      options,
      providedCapabilities,
      sectorVocabularies,
      skillMaps,
      diagnostics,
    );
  }
  validateSkillOrdering(missionFiles, skillMaps, diagnostics);

  return dedupeDiagnostics(diagnostics);
}

function validatePackDatasets(
  pack: { file: string; dir: string; doc: PackDoc },
  diagnostics: PackDiagnostic[],
) {
  const datasets = Array.isArray(pack.doc.datasets) ? pack.doc.datasets : [];
  datasets.forEach((ds, i) => {
    if (typeof ds !== "string") return;
    const resolved = resolveSafePath(pack.dir, ds, pack.file, `/datasets/${i}`);
    if (typeof resolved === "string") {
      const missing = assertFileExists(resolved, ds, pack.file, `/datasets/${i}`);
      if (missing) diagnostics.push(missing);
    } else diagnostics.push(resolved);
  });
}

function validateDiagnosticSemantics(
  doc: DiagnosticDoc,
  file: string,
  diagnostics: PackDiagnostic[],
) {
  const questions = Array.isArray(doc.questions) ? doc.questions : [];
  questions.forEach((q, qi) => {
    const options = Array.isArray(q.options) ? q.options : [];
    const ids = new Set(options.map((o) => o.id));
    if (typeof q.correct_option === "string" && !ids.has(q.correct_option)) {
      diagnostics.push(
        diagnostic(
          "DIAGNOSTIC_INVALID",
          `correct_option not found in options: ${q.correct_option}`,
          { file, path: `/questions/${qi}/correct_option` },
        ),
      );
    }
  });
}

function validateMission(
  doc: MissionDoc,
  file: string,
  dir: string,
  options: ValidateOptions,
  providedCapabilities: Set<string>,
  sectorVocabularies: Vocabulary[],
  skillMaps: SkillMaps,
  diagnostics: PackDiagnostic[],
) {
  validateSkills(doc, file, skillMaps, diagnostics);
  validateMissionQuality(doc, file, dir, skillMaps, diagnostics);
  const requiredCaps = Array.isArray(doc.requires_capabilities) ? doc.requires_capabilities : [];
  for (let i = 0; i < requiredCaps.length; i++) {
    const cap = requiredCaps[i];
    if (
      typeof cap === "string" &&
      providedCapabilities.size > 0 &&
      !providedCapabilities.has(cap)
    ) {
      diagnostics.push(
        diagnostic(
          "UNMET_CAPABILITY",
          `Required capability not provided by loaded sector packs: ${cap}`,
          { file, path: `/requires_capabilities/${i}` },
        ),
      );
    }
  }

  checkRefFile(dir, doc.brief, file, "/brief", diagnostics);
  checkRefFile(dir, doc.reference_answer, file, "/reference_answer", diagnostics);
  checkRefFile(dir, doc.hints, file, "/hints", diagnostics);

  const evidence = Array.isArray(doc.evidence) ? doc.evidence : [];
  evidence.forEach((ref, i) => checkRefPath(dir, ref, file, `/evidence/${i}`, diagnostics));
  const eor = Array.isArray(doc.evidence_on_request) ? doc.evidence_on_request : [];
  eor.forEach((item, i) => {
    const entry = item as { file?: unknown };
    if (typeof entry.file === "string")
      checkRefPath(dir, entry.file, file, `/evidence_on_request/${i}/file`, diagnostics);
  });

  validateInvestigate(doc, file, diagnostics);
  validateScoring(doc, file, diagnostics);
  validateBuild(doc, file, dir, options, diagnostics);
  validatePlaceholders(doc, file, dir, sectorVocabularies, diagnostics);
}

function checkRefFile(
  dir: string,
  ref: unknown,
  file: string,
  path: string,
  diagnostics: PackDiagnostic[],
) {
  if (typeof ref !== "string") return;
  const resolved = resolveSafePath(dir, ref, file, path);
  if (typeof resolved === "string") {
    const missing = assertFileExists(resolved, ref, file, path);
    if (missing) diagnostics.push(missing);
  } else diagnostics.push(resolved);
}

function checkRefPath(
  dir: string,
  ref: unknown,
  file: string,
  path: string,
  diagnostics: PackDiagnostic[],
) {
  if (typeof ref !== "string") return;
  const resolved = resolveSafePath(dir, ref, file, path);
  if (typeof resolved === "string") {
    if (!existsSync(resolved))
      diagnostics.push(
        diagnostic("FILE_MISSING", `Missing referenced path: ${ref}`, { file, path }),
      );
  } else diagnostics.push(resolved);
}

function validateInvestigate(doc: MissionDoc, file: string, diagnostics: PackDiagnostic[]) {
  const inv = doc.investigate as MissionInvestigate | undefined;
  if (!inv || typeof inv !== "object") return;
  const accepted = Array.isArray(inv.accepted_citations) ? inv.accepted_citations : [];
  const evidenceOnRequest = Array.isArray(doc.evidence_on_request) ? doc.evidence_on_request : [];
  const evidence = new Set<string>([
    ...(Array.isArray(doc.evidence)
      ? doc.evidence.filter((x): x is string => typeof x === "string")
      : []),
    ...evidenceOnRequest
      .map((x) => (x as { file?: unknown }).file)
      .filter((x): x is string => typeof x === "string"),
  ]);
  accepted.forEach((cit, i) => {
    if (typeof cit !== "string") return;
    const m = /^(.+):(\d+)$/.exec(cit);
    if (!m) {
      diagnostics.push(
        diagnostic("INVALID_CITATION", `Invalid citation format: ${cit}`, {
          file,
          path: `/investigate/accepted_citations/${i}`,
        }),
      );
      return;
    }
    const [, ref] = m;
    if (!evidence.has(ref)) {
      diagnostics.push(
        diagnostic("INVALID_CITATION", `Citation references unknown evidence: ${cit}`, {
          file,
          path: `/investigate/accepted_citations/${i}`,
        }),
      );
    }
  });
  if (
    typeof inv.required_citations === "number" &&
    typeof inv.max_citations === "number" &&
    inv.required_citations > inv.max_citations
  ) {
    diagnostics.push(
      diagnostic("SCHEMA_INVALID", "required_citations cannot exceed max_citations", {
        file,
        path: "/investigate/required_citations",
      }),
    );
  }
}

function validateScoring(doc: MissionDoc, file: string, diagnostics: PackDiagnostic[]) {
  const scoring = doc.scoring as Record<string, unknown> | undefined;
  if (!scoring || typeof scoring !== "object") return;
  for (const dim of ["thinking", "judgment", "practical"] as const) {
    const block = scoring[dim];
    if (!block || typeof block !== "object") continue;
    const total = Object.values(block as Record<string, unknown>)
      .filter((v): v is number => typeof v === "number")
      .reduce((a, b) => a + b, 0);
    if (total !== 100) {
      diagnostics.push(
        diagnostic("INVALID_WEIGHTS", `${dim} scoring weights must total 100, got ${total}`, {
          file,
          path: `/scoring/${dim}`,
        }),
      );
    }
  }
}

function validateBuild(
  doc: MissionDoc,
  file: string,
  dir: string,
  options: ValidateOptions,
  diagnostics: PackDiagnostic[],
) {
  const build = doc.build as MissionBuild | undefined;
  if (!build || typeof build !== "object") return;
  const runtime = build.runtime;
  const tests = Array.isArray(build.tests) ? build.tests : [];
  if (runtime !== "document" && tests.length === 0) {
    diagnostics.push(
      diagnostic("SCHEMA_INVALID", "Non-document runtime must include at least one test", {
        file,
        path: "/build/tests",
      }),
    );
  }
  if (typeof build.starter === "string") {
    const resolved = resolveSafePath(dir, build.starter, file, "/build/starter");
    if (typeof resolved === "string") {
      const missing = assertDirExists(resolved, build.starter, file, "/build/starter");
      if (missing) diagnostics.push(missing);
    } else diagnostics.push(resolved);
  }
  if (typeof build.solution === "string") {
    const resolved = resolveSafePath(dir, build.solution, file, "/build/solution");
    if (typeof resolved === "string") {
      const missing = assertDirExists(resolved, build.solution, file, "/build/solution");
      if (missing) diagnostics.push(missing);
    } else diagnostics.push(resolved);
  } else if (!options.published) {
    diagnostics.push(
      diagnostic("SCHEMA_INVALID", "Authoring mission requires build.solution", {
        file,
        path: "/build/solution",
      }),
    );
  }
  tests.forEach((t, i) => {
    if (t && typeof t.file === "string")
      checkRefFile(dir, t.file, file, `/build/tests/${i}/file`, diagnostics);
  });
  const data = Array.isArray(build.data) ? build.data : [];
  data.forEach((entry, i) => {
    if (entry && typeof entry.file === "string") {
      checkRefFile(dir, entry.file, file, `/build/data/${i}/file`, diagnostics);
      const resolved = resolveSafePath(dir, entry.file, file, `/build/data/${i}/file`);
      if (
        typeof resolved === "string" &&
        !resolved.endsWith(".csv") &&
        !resolved.endsWith(".sql")
      ) {
        diagnostics.push(
          diagnostic("SCHEMA_INVALID", "Data file must be a .csv or .sql file", {
            file,
            path: `/build/data/${i}/file`,
          }),
        );
      }
    }
  });
}

function validatePlaceholders(
  doc: MissionDoc,
  file: string,
  dir: string,
  sectorVocabularies: Vocabulary[],
  diagnostics: PackDiagnostic[],
) {
  const refs: string[] = [];
  for (const key of ["brief", "reference_answer", "hints"] as const) {
    const ref = doc[key];
    if (typeof ref === "string") refs.push(ref);
  }
  const evidence = Array.isArray(doc.evidence) ? doc.evidence : [];
  for (const ref of evidence) if (typeof ref === "string") refs.push(ref);
  const evidenceOnRequest = Array.isArray(doc.evidence_on_request) ? doc.evidence_on_request : [];
  for (const item of evidenceOnRequest) {
    const ref = (item as { file?: unknown }).file;
    if (typeof ref === "string") refs.push(ref);
  }

  const keys = new Set<string>();
  if (typeof doc.title === "string") collectPlaceholderKeys(doc.title, keys);
  for (const ref of refs) {
    const resolved = resolveSafePath(dir, ref, file, "/");
    if (typeof resolved !== "string" || !existsSync(resolved)) continue;
    try {
      collectPlaceholderKeys(readFileSync(resolved, "utf8"), keys);
    } catch {
      diagnostics.push(
        diagnostic("IO_ERROR", `Could not read referenced file: ${ref}`, {
          file,
          path: ref,
        }),
      );
    }
  }

  for (const key of keys) {
    const unresolved =
      sectorVocabularies.length === 0 ||
      sectorVocabularies.some((vocabulary) => typeof vocabulary[key] !== "string");
    if (unresolved) {
      diagnostics.push(
        diagnostic(
          "UNRESOLVED_PLACEHOLDER",
          `Placeholder {{${key}}} is not provided by every sector pack`,
          { file, path: "/title" },
        ),
      );
    }
  }
}

function collectPlaceholderKeys(text: string, keys: Set<string>) {
  for (const match of text.matchAll(/{{\s*([A-Za-z0-9_.-]+)\s*}}/g)) {
    if (match[1]) keys.add(match[1]);
  }
}

function loadSkillMaps(diagnostics: PackDiagnostic[]): SkillMaps {
  const file = resolve(rolesDir, "skill-maps.yaml");
  if (!existsSync(file)) {
    diagnostics.push(
      diagnostic("FILE_MISSING", "skill map file is missing: starter-pack/roles/skill-maps.yaml", {
        file: "starter-pack/roles/skill-maps.yaml",
      }),
    );
    return new Map();
  }
  const { value, diagnostics: parseDiags } = readYamlFile(file);
  diagnostics.push(...parseDiags);
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    diagnostics.push(
      diagnostic("SCHEMA_INVALID", "skill-maps.yaml must contain an object", { file }),
    );
    return new Map();
  }
  const maps = (value as { skill_maps?: unknown }).skill_maps;
  if (!Array.isArray(maps)) {
    diagnostics.push(
      diagnostic("SCHEMA_INVALID", "skill_maps must be an array", { file, path: "/skill_maps" }),
    );
    return new Map();
  }

  const result: SkillMaps = new Map();
  const seen = new Set<string>();
  maps.forEach((raw, index) => {
    const doc = raw as SkillMapDocument;
    const spec = typeof doc.specialization_id === "string" ? doc.specialization_id : "";
    const path = `/skill_maps/${index}`;
    if (!spec) {
      diagnostics.push(
        diagnostic("SCHEMA_INVALID", "skill map entry has no specialization_id", { file, path }),
      );
      return;
    }
    if (seen.has(spec)) {
      diagnostics.push(
        diagnostic("SCHEMA_INVALID", `duplicate specialization_id in skill map: ${spec}`, {
          file,
          path,
        }),
      );
      return;
    }
    seen.add(spec);

    const subSkills = new Map<string, string[]>();
    const topSkills = Array.isArray(doc.skills) ? doc.skills : [];
    if (topSkills.length === 0) {
      diagnostics.push(
        diagnostic("SCHEMA_INVALID", `skill map for ${spec} has no top-level skills`, {
          file,
          path,
        }),
      );
      return;
    }
    const topIds: string[] = [];
    topSkills.forEach((top, topIndex) => {
      const topId = typeof top.id === "string" ? top.id : "";
      const topPath = `${path}/skills/${topIndex}`;
      if (!topId) {
        diagnostics.push(
          diagnostic("SCHEMA_INVALID", "top-level skill has no id", { file, path: topPath }),
        );
        return;
      }
      topIds.push(topId);
      const subs = Array.isArray(top.sub_skills) ? top.sub_skills : [];
      if (subs.length < 3 || subs.length > 5) {
        diagnostics.push(
          diagnostic(
            "SCHEMA_INVALID",
            `top-level skill ${topId} must have 3-5 sub-skills, got ${subs.length}`,
            { file, path: `${topPath}/sub_skills` },
          ),
        );
      }
      subs.forEach((sub, subIndex) => {
        const subId = typeof sub.id === "string" ? sub.id : "";
        const subPath = `${topPath}/sub_skills/${subIndex}`;
        if (!subId) {
          diagnostics.push(
            diagnostic("SCHEMA_INVALID", "sub-skill has no id", { file, path: subPath }),
          );
          return;
        }
        if (subSkills.has(subId)) {
          diagnostics.push(
            diagnostic("SCHEMA_INVALID", `duplicate sub-skill id: ${subId}`, {
              file,
              path: subPath,
            }),
          );
          return;
        }
        const prerequisites = Array.isArray(sub.prerequisites)
          ? sub.prerequisites.filter((item): item is string => typeof item === "string")
          : [];
        subSkills.set(subId, prerequisites);
      });
    });

    const roleIds = roleSkillIds(spec);
    if (roleIds !== null) {
      const missing = topIds.filter((id) => !roleIds.has(id));
      const extra = [...roleIds].filter((id) => !topIds.includes(id));
      if (missing.length > 0 || extra.length > 0) {
        diagnostics.push(
          diagnostic(
            "SCHEMA_INVALID",
            `skill map top-level ids do not match role file for ${spec} (missing: ${missing.join(", ") || "none"}; extra: ${extra.join(", ") || "none"})`,
            { file, path },
          ),
        );
      }
    }

    for (const [subId, prerequisites] of subSkills) {
      for (const prerequisite of prerequisites) {
        if (!subSkills.has(prerequisite)) {
          diagnostics.push(
            diagnostic(
              "SCHEMA_INVALID",
              `sub-skill ${subId} has unknown prerequisite ${prerequisite}`,
              { file, path },
            ),
          );
        }
      }
    }
    if (hasSkillCycle(subSkills)) {
      diagnostics.push(
        diagnostic("SCHEMA_INVALID", `skill map for ${spec} has a prerequisite cycle`, {
          file,
          path,
        }),
      );
    }
    result.set(spec, subSkills);
  });
  return result;
}

function roleSkillIds(spec: string): Set<string> | null {
  const catalogFile = resolve(rolesDir, "catalog.yaml");
  if (!existsSync(catalogFile)) return null;
  const { value } = readYamlFile(catalogFile);
  if (!value || typeof value !== "object") return null;
  const specializations = (value as { specializations?: unknown }).specializations;
  if (!Array.isArray(specializations)) return null;
  const entry = (specializations as Array<{ id?: string; role_file?: string }>).find(
    (item) => item.id === spec,
  );
  const roleFile = typeof entry?.role_file === "string" ? entry.role_file : null;
  if (!roleFile) return null;
  const rolePath = resolve(rolesDir, roleFile);
  if (!existsSync(rolePath)) return null;
  const { value: roleValue } = readYamlFile(rolePath);
  if (!roleValue || typeof roleValue !== "object") return null;
  const skills = (roleValue as { skills?: unknown }).skills;
  if (!Array.isArray(skills)) return null;
  return new Set(
    skills
      .filter((item): item is { id: string } => typeof (item as { id?: unknown }).id === "string")
      .map((item) => (item as { id: string }).id),
  );
}

function hasSkillCycle(subSkills: Map<string, string[]>): boolean {
  const visiting = new Set<string>();
  const visited = new Set<string>();
  const visit = (id: string): boolean => {
    if (visiting.has(id)) return true;
    if (visited.has(id)) return false;
    visiting.add(id);
    for (const prerequisite of subSkills.get(id) ?? []) {
      if (visit(prerequisite)) return true;
    }
    visiting.delete(id);
    visited.add(id);
    return false;
  };
  for (const id of subSkills.keys()) {
    if (visit(id)) return true;
  }
  return false;
}

function validateSkills(
  doc: MissionDoc,
  file: string,
  skillMaps: SkillMaps,
  diagnostics: PackDiagnostic[],
) {
  const spec = typeof doc.specialization === "string" ? doc.specialization : "";
  const subSkills = skillMaps.get(spec);
  if (!subSkills) return;
  const skills = Array.isArray(doc.skills) ? doc.skills : [];
  if (skills.length === 0) {
    diagnostics.push(
      diagnostic("SCHEMA_INVALID", "mission must tag at least one sub-skill", {
        file,
        path: "/skills",
      }),
    );
    return;
  }
  skills.forEach((skill, index) => {
    if (typeof skill !== "string") return;
    if (!subSkills.has(skill)) {
      diagnostics.push(
        diagnostic("SKILL_UNKNOWN", `unknown sub-skill ${skill} for specialization ${spec}`, {
          file,
          path: `/skills/${index}`,
        }),
      );
    }
  });
}

function validateSkillOrdering(
  missionFiles: string[],
  skillMaps: SkillMaps,
  diagnostics: PackDiagnostic[],
) {
  const bySpec = new Map<string, Array<{ file: string; sequence: number; skills: string[] }>>();
  for (const file of missionFiles) {
    const { value } = readYamlFile(file);
    if (!value || typeof value !== "object") continue;
    const doc = value as MissionDoc;
    const spec = typeof doc.specialization === "string" ? doc.specialization : "";
    if (!skillMaps.has(spec)) continue;
    const skills = Array.isArray(doc.skills)
      ? doc.skills.filter((item): item is string => typeof item === "string")
      : [];
    const sequence = typeof doc.sequence === "number" ? doc.sequence : 0;
    const list = bySpec.get(spec) ?? [];
    list.push({ file, sequence, skills });
    bySpec.set(spec, list);
  }
  for (const [spec, missions] of bySpec) {
    missions.sort((left, right) => left.sequence - right.sequence);
    const covered = new Set<string>();
    for (const mission of missions) {
      for (const skill of mission.skills) {
        for (const prerequisite of skillMaps.get(spec)?.get(skill) ?? []) {
          if (!covered.has(prerequisite) && !mission.skills.includes(prerequisite)) {
            diagnostics.push(
              diagnostic(
                "SKILL_ORDER",
                `sub-skill ${skill} is used before its prerequisite ${prerequisite}`,
                { file: mission.file, path: "/skills" },
              ),
            );
          }
        }
      }
      for (const skill of mission.skills) covered.add(skill);
    }
  }
}

function validateMissionQuality(
  doc: MissionDoc,
  file: string,
  dir: string,
  skillMaps: SkillMaps,
  diagnostics: PackDiagnostic[],
) {
  const spec = typeof doc.specialization === "string" ? doc.specialization : "";
  if (!skillMaps.has(spec)) return;
  validateWhyWrong(doc, file, diagnostics);
  validateHints(doc, dir, file, diagnostics);
  validateTestBehaviour(doc, dir, file, diagnostics);
  validateCitationEvidence(doc, dir, file, diagnostics);
}

function validateWhyWrong(doc: MissionDoc, file: string, diagnostics: PackDiagnostic[]) {
  const investigate = doc.investigate as
    | {
        root_causes?: Array<{
          id?: string;
          correct?: boolean;
          why_right?: string;
          why_wrong?: string;
        }>;
      }
    | undefined;
  const causes = Array.isArray(investigate?.root_causes) ? investigate.root_causes : [];
  causes.forEach((cause, index) => {
    if (!cause) return;
    if (
      cause.correct === true &&
      (typeof cause.why_right !== "string" || cause.why_right.trim() === "")
    ) {
      diagnostics.push(
        diagnostic(
          "SCHEMA_INVALID",
          `root cause ${cause.id ?? index} is correct but has no why_right explanation`,
          {
            file,
            path: `/investigate/root_causes/${index}/why_right`,
          },
        ),
      );
    }
    if (
      cause.correct === false &&
      (typeof cause.why_wrong !== "string" || cause.why_wrong.trim() === "")
    ) {
      diagnostics.push(
        diagnostic(
          "SCHEMA_INVALID",
          `root cause ${cause.id ?? index} is wrong but has no why_wrong explanation`,
          {
            file,
            path: `/investigate/root_causes/${index}/why_wrong`,
          },
        ),
      );
    }
  });
  const decide = doc.decide as
    | { options?: Array<{ id?: string; points?: number; why_right?: string; why_wrong?: string }> }
    | undefined;
  const options = Array.isArray(decide?.options) ? decide.options : [];
  const maxPoints = Math.max(
    ...options.map((option) => (typeof option?.points === "number" ? option.points : 0)),
  );
  options.forEach((option, index) => {
    if (!option) return;
    const points = typeof option?.points === "number" ? option.points : 0;
    if (
      points === maxPoints &&
      (typeof option.why_right !== "string" || option.why_right.trim() === "")
    ) {
      diagnostics.push(
        diagnostic(
          "SCHEMA_INVALID",
          `decision option ${option.id ?? index} is best but has no why_right explanation`,
          {
            file,
            path: `/decide/options/${index}/why_right`,
          },
        ),
      );
    }
    if (
      points < maxPoints &&
      (typeof option.why_wrong !== "string" || option.why_wrong.trim() === "")
    ) {
      diagnostics.push(
        diagnostic(
          "SCHEMA_INVALID",
          `decision option ${option.id ?? index} is not best but has no why_wrong explanation`,
          {
            file,
            path: `/decide/options/${index}/why_wrong`,
          },
        ),
      );
    }
  });
}

function validateHints(doc: MissionDoc, dir: string, file: string, diagnostics: PackDiagnostic[]) {
  const hintsRef = typeof doc.hints === "string" ? doc.hints : "";
  if (!hintsRef) return;
  const resolved = resolveSafePath(dir, hintsRef, file, "/hints");
  if (typeof resolved !== "string" || !existsSync(resolved)) return;
  const text = readFileSync(resolved, "utf8");
  const sections = (text.match(/^## Hint \d+\s*$/gm) ?? []).length;
  if (sections !== 3) {
    diagnostics.push(
      diagnostic(
        "SCHEMA_INVALID",
        `hints.md must have exactly three levels (## Hint 1/2/3), found ${sections}`,
        {
          file,
          path: "/hints",
        },
      ),
    );
  }
}

function validateTestBehaviour(
  doc: MissionDoc,
  dir: string,
  file: string,
  diagnostics: PackDiagnostic[],
) {
  const build = doc.build as MissionBuild | undefined;
  const tests = Array.isArray(build?.tests) ? build.tests : [];
  let assertCount = 0;
  for (const test of tests) {
    const testRef = typeof test.file === "string" ? test.file : "";
    if (!testRef) continue;
    const resolved = resolveSafePath(dir, testRef, file, "/build/tests");
    if (typeof resolved !== "string" || !existsSync(resolved)) continue;
    const source = readFileSync(resolved, "utf8");
    if (/\._[a-zA-Z]/.test(source)) {
      diagnostics.push(
        diagnostic("SCHEMA_INVALID", `test ${testRef} accesses a private attribute`, {
          file,
          path: "/build/tests",
        }),
      );
    }
    assertCount += (source.match(/\bassert\b/g) ?? []).length;
  }
  if (tests.length > 0 && assertCount < 2) {
    diagnostics.push(
      diagnostic(
        "SCHEMA_INVALID",
        `mission tests must include at least two assertions (edge cases), found ${assertCount}`,
        {
          file,
          path: "/build/tests",
        },
      ),
    );
  }
}

function validateCitationEvidence(
  doc: MissionDoc,
  dir: string,
  file: string,
  diagnostics: PackDiagnostic[],
) {
  const investigate = doc.investigate as { accepted_citations?: unknown } | undefined;
  const accepted = Array.isArray(investigate?.accepted_citations)
    ? investigate.accepted_citations
    : [];
  for (const citation of accepted) {
    if (typeof citation !== "string") continue;
    const lastColon = citation.lastIndexOf(":");
    if (lastColon < 0) continue;
    const refPath = citation.slice(0, lastColon);
    const resolved = resolveSafePath(dir, refPath, file, "/investigate/accepted_citations");
    if (typeof resolved !== "string" || !existsSync(resolved)) continue;
    const content = readFileSync(resolved, "utf8");
    if (content.includes("raise NotImplementedError")) {
      diagnostics.push(
        diagnostic("SCHEMA_INVALID", `accepted citation ${citation} points at an unwritten stub`, {
          file,
          path: "/investigate/accepted_citations",
        }),
      );
    }
  }
}

function dedupeDiagnostics(diagnostics: PackDiagnostic[]): PackDiagnostic[] {
  const seen = new Set<string>();
  return diagnostics.filter((d) => {
    const key = `${d.code}|${d.file ?? ""}|${d.path ?? ""}|${d.message}`;
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
