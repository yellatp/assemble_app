import { dirname } from "node:path";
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
      diagnostics,
    );
  }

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
  diagnostics: PackDiagnostic[],
) {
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

function dedupeDiagnostics(diagnostics: PackDiagnostic[]): PackDiagnostic[] {
  const seen = new Set<string>();
  return diagnostics.filter((d) => {
    const key = `${d.code}|${d.file ?? ""}|${d.path ?? ""}|${d.message}`;
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
