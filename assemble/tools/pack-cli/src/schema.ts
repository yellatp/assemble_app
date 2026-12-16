import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";
import type { ErrorObject, ValidateFunction } from "ajv";
import { SCHEMA_FILES } from "@assemble/schemas";
import { diagnostic, type PackDiagnostic } from "./diagnostics.ts";

const here = dirname(fileURLToPath(import.meta.url));
const schemasRoot = resolve(here, "../../../packages/schemas");

export type Validators = {
  pack: ValidateFunction;
  mission: ValidateFunction;
  diagnostic: ValidateFunction;
  catalog: ValidateFunction;
};

export function loadValidators(): Validators {
  const ajv = new Ajv2020({ allErrors: true, strict: false });
  const load = (name: keyof typeof SCHEMA_FILES) => {
    const file = resolve(schemasRoot, SCHEMA_FILES[name]);
    const schema = JSON.parse(readFileSync(file, "utf8"));
    return ajv.compile(schema);
  };
  return {
    pack: load("pack"),
    mission: load("mission"),
    diagnostic: load("diagnostic"),
    catalog: load("catalog"),
  };
}

export function schemaErrors(
  validate: ValidateFunction,
  value: unknown,
  file: string,
): PackDiagnostic[] {
  const ok = validate(value);
  if (ok) return [];
  return (validate.errors ?? []).map((err: ErrorObject) =>
    diagnostic(
      "SCHEMA_INVALID",
      `${err.instancePath || "/"} ${err.message ?? "invalid"}${formatParams(err)}`,
      { file, path: err.instancePath || "/" },
    ),
  );
}

function formatParams(err: ErrorObject): string {
  if (!err.params) return "";
  const params = err.params as Record<string, unknown>;
  if (typeof params.missingProperty === "string") return ` (${params.missingProperty})`;
  if (typeof params.additionalProperty === "string") return ` (${params.additionalProperty})`;
  return "";
}
