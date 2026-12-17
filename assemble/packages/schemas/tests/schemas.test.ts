import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { SCHEMA_FILES } from "../src/index";

const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function readSchema(file: string): Record<string, unknown> {
  return JSON.parse(readFileSync(resolve(packageRoot, file), "utf8")) as Record<string, unknown>;
}

describe("schema documents", () => {
  it("parses the pinned draft 2020-12 schemas", () => {
    for (const file of Object.values(SCHEMA_FILES)) {
      const schema = readSchema(file);
      expect(schema.$schema).toBe("https://json-schema.org/draft/2020-12/schema");
      expect(schema.type).toBe("object");
      expect(schema.additionalProperties).toBe(false);
    }
  });

  it("requires the pack identity fields", () => {
    expect(readSchema(SCHEMA_FILES.pack).required).toEqual([
      "id",
      "type",
      "version",
      "min_app_version",
      "dependencies",
    ]);
  });

  it("requires sector and specialization pack fields", () => {
    const pack = readSchema(SCHEMA_FILES.pack) as { allOf?: Array<Record<string, unknown>> };
    expect(JSON.stringify(pack.allOf)).toContain('"sector"');
    expect(JSON.stringify(pack.allOf)).toContain('"specialization"');
  });

  it("requires all seven mission step sections", () => {
    const required = readSchema(SCHEMA_FILES.mission).required;
    expect(required).toEqual(
      expect.arrayContaining(["investigate", "decide", "build", "defend", "reflect", "scoring"]),
    );
    expect(required).toContain("brief");
    expect(required).toContain("evidence_on_request");
  });

  it("allows mission build solution to be omitted from schema shape", () => {
    const mission = readSchema(SCHEMA_FILES.mission) as {
      properties: { build: { required: string[] } };
    };
    const buildRequired = mission.properties.build.required;
    expect(buildRequired).toContain("runtime");
    expect(buildRequired).not.toContain("solution");
  });

  it("limits app config to at most two sectors", () => {
    const config = readSchema(SCHEMA_FILES.appConfig) as {
      required: string[];
      properties: Record<
        string,
        {
          maximum?: number;
          properties?: Record<string, { maxItems?: number; enum?: string[] }>;
          required?: string[];
        }
      >;
    };
    expect(config.required).toContain("fixedInstall");
    expect(config.properties.maxSectors.maximum).toBe(2);
    expect(config.properties.fixedInstall.properties?.sectors.maxItems).toBe(2);
  });

  it("defines diagnostic questions shape", () => {
    const diagnostic = readSchema(SCHEMA_FILES.diagnostic) as {
      required: string[];
      properties: { questions: { minItems: number; maxItems: number } };
    };
    expect(diagnostic.required).toEqual(["questions"]);
    expect(diagnostic.properties.questions.minItems).toBe(5);
    expect(diagnostic.properties.questions.maxItems).toBe(5);
  });

  it("defines a strict signed catalog shape", () => {
    const catalog = readSchema(SCHEMA_FILES.catalog) as {
      required: string[];
      properties: {
        catalog_version: { minimum: number };
        packs: { items: { required: string[]; properties: Record<string, unknown> } };
      };
    };
    const pack = catalog.properties.packs.items;
    expect(catalog.required).toEqual(["catalog_version", "packs"]);
    expect(catalog.properties.catalog_version.minimum).toBe(1);
    expect(pack.required).toEqual([
      "id",
      "type",
      "version",
      "min_app_version",
      "dependencies",
      "url",
      "sha256",
      "size_bytes",
    ]);
    expect(pack.properties.sha256).toMatchObject({ type: "string", pattern: "^[0-9a-f]{64}$" });
    expect(pack.properties.size_bytes).toMatchObject({ type: "integer", minimum: 0 });
  });
});
