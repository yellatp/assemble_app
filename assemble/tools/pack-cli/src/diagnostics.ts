export type DiagnosticCode =
  | "SCHEMA_INVALID"
  | "YAML_PARSE_ERROR"
  | "FILE_MISSING"
  | "UNSAFE_PATH"
  | "UNMET_CAPABILITY"
  | "INVALID_WEIGHTS"
  | "INVALID_CITATION"
  | "UNRESOLVED_PLACEHOLDER"
  | "DIAGNOSTIC_INVALID"
  | "VERIFY_FAILED"
  | "IO_ERROR"
  | "CATALOG_INVALID"
  | "SIGNING_FAILED"
  | "SKILL_UNKNOWN"
  | "SKILL_ORDER";

export type PackDiagnostic = {
  code: DiagnosticCode;
  message: string;
  file?: string;
  path?: string;
};

export class PackCliError extends Error {
  diagnostics: PackDiagnostic[];

  constructor(diagnostics: PackDiagnostic[]) {
    super(formatDiagnostics(diagnostics));
    this.name = "PackCliError";
    this.diagnostics = diagnostics;
  }
}

export function formatDiagnostics(diagnostics: PackDiagnostic[]): string {
  return diagnostics
    .map((d) => {
      const loc = [d.file, d.path].filter(Boolean).join(" ");
      return `${d.code}${loc ? ` ${loc}` : ""}: ${d.message}`;
    })
    .join("\n");
}

export function diagnostic(
  code: DiagnosticCode,
  message: string,
  opts: { file?: string; path?: string } = {},
): PackDiagnostic {
  return { code, message, ...opts };
}
