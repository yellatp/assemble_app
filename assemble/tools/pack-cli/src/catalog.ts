import { Buffer } from "node:buffer";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, readFileSync, readdirSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import type {
  Catalog,
  CatalogDomain,
  CatalogPack,
  CatalogPathFamily,
  CatalogSpecialization,
  ExperienceBand,
  PackType,
} from "@assemble/schemas";
import { parse, stringify } from "yaml";
import { PackCliError, diagnostic } from "./diagnostics.ts";
import { collectNamedFiles, isSafeRelativePath, readYamlFile } from "./fs-utils.ts";
import { loadValidators, schemaErrors } from "./schema.ts";

const LOCAL_HEADER_SIZE = 30;
const CENTRAL_HEADER_SIZE = 46;
const EOCD_SIZE = 22;
const ZIP_VERSION = 20;
const ZIP_METHOD_STORE = 0;
const ZIP_FLAGS_UTF8 = 0x0800;
const DOS_TIME = 0;
const DOS_DATE = 0x0021;

const crcTable = (() => {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let value = i;
    for (let bit = 0; bit < 8; bit++) {
      value = value & 1 ? 0xedb88320 ^ (value >>> 1) : value >>> 1;
    }
    table[i] = value >>> 0;
  }
  return table;
})();

export type CatalogArchive = {
  filename: string;
  data: Buffer;
};

export type CatalogBuild = {
  catalog: Catalog;
  archives: CatalogArchive[];
  bytes: Buffer;
};

type ZipEntry = {
  name: string;
  data: Buffer;
};

type PackManifest = {
  id: string;
  type: PackType;
  version: string;
  min_app_version: string;
  dependencies: Record<string, string>;
  display_name?: string;
  neutral: boolean;
  provides: string[];
};

export function serializeCatalog(catalog: Catalog): Buffer {
  const packs = [...catalog.packs]
    .sort(comparePacks)
    .map((pack) => {
      const dependencies = Object.keys(pack.dependencies)
        .sort(compareStrings)
        .map((name) => `${JSON.stringify(name)}:${JSON.stringify(pack.dependencies[name])}`)
        .join(",");
      const fields = [
        `"id":${JSON.stringify(pack.id)}`,
        `"type":${JSON.stringify(pack.type)}`,
        `"version":${JSON.stringify(pack.version)}`,
        `"min_app_version":${JSON.stringify(pack.min_app_version)}`,
        `"dependencies":{${dependencies}}`,
      ];
      if (pack.display_name !== undefined) {
        fields.push(`"display_name":${JSON.stringify(pack.display_name)}`);
      }
      if (pack.neutral) fields.push('"neutral":true');
      if (pack.provides && pack.provides.length > 0) {
        fields.push(
          `"provides":[${pack.provides.map((value) => JSON.stringify(value)).join(",")}]`,
        );
      }
      fields.push(
        `"url":${JSON.stringify(pack.url)}`,
        `"sha256":${JSON.stringify(pack.sha256)}`,
        `"size_bytes":${pack.size_bytes}`,
      );
      return `{${fields.join(",")}}`;
    })
    .join(",");
  const families = catalog.path_families ?? [];
  const familiesJson =
    families.length === 0
      ? ""
      : `,"path_families":[${[...families]
          .sort((a, b) => compareStrings(a.id, b.id))
          .map(serializePathFamily)
          .join(",")}]`;
  return Buffer.from(
    `{"catalog_version":${catalog.catalog_version},"packs":[${packs}]${familiesJson}}`,
    "utf8",
  );
}

function serializePathFamily(family: CatalogPathFamily): string {
  const domains = [...family.domains]
    .sort((a, b) => compareStrings(a.id, b.id))
    .map(
      (domain) =>
        `{"id":${JSON.stringify(domain.id)},"display_name":${JSON.stringify(
          domain.display_name,
        )},"pack_id":${JSON.stringify(domain.pack_id)}}`,
    )
    .join(",");
  const specializations = [...family.specializations]
    .sort((a, b) => compareStrings(a.id, b.id))
    .map((specialization) => serializeSpecialization(specialization))
    .join(",");
  return `{"id":${JSON.stringify(family.id)},"display_name":${JSON.stringify(
    family.display_name,
  )},"availability":${JSON.stringify(family.availability)},"domains":[${domains}],"specializations":[${specializations}]}`;
}

function serializeSpecialization(specialization: CatalogSpecialization): string {
  return `{"id":${JSON.stringify(specialization.id)},"display_name":${JSON.stringify(
    specialization.display_name,
  )},"pack_id":${JSON.stringify(specialization.pack_id)},"domain_ids":[${specialization.domain_ids
    .map((value) => JSON.stringify(value))
    .join(",")}],"bands":[${specialization.bands
    .map((value) => JSON.stringify(value))
    .join(",")}],"required_capabilities":[${specialization.required_capabilities
    .map((value) => JSON.stringify(value))
    .join(",")}]}`;
}

export function createZip(entries: ZipEntry[]): Buffer {
  const sorted = [...entries].sort((a, b) => compareStrings(a.name, b.name));
  const seen = new Set<string>();
  const locals: Buffer[] = [];
  const centrals: Buffer[] = [];
  let offset = 0;

  for (const entry of sorted) {
    if (!isSafeRelativePath(entry.name) || entry.name.includes("\0")) {
      throw new PackCliError([diagnostic("UNSAFE_PATH", `Unsafe ZIP entry: ${entry.name}`)]);
    }
    if (seen.has(entry.name)) {
      throw new PackCliError([diagnostic("CATALOG_INVALID", `Duplicate ZIP entry: ${entry.name}`)]);
    }
    seen.add(entry.name);

    const name = Buffer.from(entry.name, "utf8");
    if (name.length > 0xffff || entry.data.length > 0xffffffff) {
      throw new PackCliError([diagnostic("CATALOG_INVALID", `ZIP entry too large: ${entry.name}`)]);
    }
    const checksum = crc32(entry.data);

    const local = Buffer.alloc(LOCAL_HEADER_SIZE);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(ZIP_VERSION, 4);
    local.writeUInt16LE(ZIP_FLAGS_UTF8, 6);
    local.writeUInt16LE(ZIP_METHOD_STORE, 8);
    local.writeUInt16LE(DOS_TIME, 10);
    local.writeUInt16LE(DOS_DATE, 12);
    local.writeUInt32LE(checksum, 14);
    local.writeUInt32LE(entry.data.length, 18);
    local.writeUInt32LE(entry.data.length, 22);
    local.writeUInt16LE(name.length, 26);
    local.writeUInt16LE(0, 28);
    locals.push(local, name, entry.data);

    const central = Buffer.alloc(CENTRAL_HEADER_SIZE);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(ZIP_VERSION, 4);
    central.writeUInt16LE(ZIP_VERSION, 6);
    central.writeUInt16LE(ZIP_FLAGS_UTF8, 8);
    central.writeUInt16LE(ZIP_METHOD_STORE, 10);
    central.writeUInt16LE(DOS_TIME, 12);
    central.writeUInt16LE(DOS_DATE, 14);
    central.writeUInt32LE(checksum, 16);
    central.writeUInt32LE(entry.data.length, 20);
    central.writeUInt32LE(entry.data.length, 24);
    central.writeUInt16LE(name.length, 28);
    central.writeUInt16LE(0, 30);
    central.writeUInt16LE(0, 32);
    central.writeUInt16LE(0, 34);
    central.writeUInt16LE(0, 36);
    central.writeUInt32LE(0, 38);
    central.writeUInt32LE(offset, 42);
    centrals.push(central, name);

    offset += LOCAL_HEADER_SIZE + name.length + entry.data.length;
  }

  const centralSize = centrals.reduce((total, part) => total + part.length, 0);
  const end = Buffer.alloc(EOCD_SIZE);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(0, 4);
  end.writeUInt16LE(0, 6);
  end.writeUInt16LE(sorted.length, 8);
  end.writeUInt16LE(sorted.length, 10);
  end.writeUInt32LE(centralSize, 12);
  end.writeUInt32LE(offset, 16);
  end.writeUInt16LE(0, 20);

  return Buffer.concat([...locals, ...centrals, end]);
}

export function buildCatalog(source: string, baseUrl: string): CatalogBuild {
  const root = resolve(source);
  if (!existsSync(root) || !lstatSync(root).isDirectory()) {
    throw new PackCliError([diagnostic("IO_ERROR", `Source directory does not exist: ${source}`)]);
  }
  if (!baseUrl) {
    throw new PackCliError([diagnostic("CATALOG_INVALID", "base URL is required")]);
  }

  const validators = loadValidators();
  const manifestFiles = collectNamedFiles(root, "pack.yaml");
  if (manifestFiles.length === 0) {
    throw new PackCliError([diagnostic("CATALOG_INVALID", `No pack.yaml found under: ${source}`)]);
  }

  const archives: CatalogArchive[] = [];
  const packs: CatalogPack[] = [];
  const usedFilenames = new Set<string>();

  for (const file of manifestFiles) {
    const manifest = readPackManifest(file, validators.pack);
    const filename = `${manifest.id}-${manifest.version}.zip`;
    if (!isSafeRelativePath(filename) || filename.includes("/") || filename.includes("\\")) {
      throw new PackCliError([
        diagnostic("CATALOG_INVALID", `Invalid pack filename: ${filename}`, { file }),
      ]);
    }
    if (usedFilenames.has(filename)) {
      throw new PackCliError([
        diagnostic("CATALOG_INVALID", `Duplicate pack filename: ${filename}`, { file }),
      ]);
    }
    usedFilenames.add(filename);

    const data = createZip(collectPackFiles(dirname(file)));
    archives.push({ filename, data });
    packs.push({
      id: manifest.id,
      type: manifest.type,
      version: manifest.version,
      min_app_version: manifest.min_app_version,
      dependencies: manifest.dependencies,
      display_name: manifest.display_name,
      neutral: manifest.neutral,
      provides: manifest.provides,
      url: `${baseUrl.replace(/\/$/, "")}/${encodeURIComponent(filename)}`,
      sha256: createHash("sha256").update(data).digest("hex"),
      size_bytes: data.length,
    });
  }

  packs.sort(comparePacks);
  const path_families = readPathFamilies(root);
  const catalog: Catalog = { catalog_version: readCatalogVersion(root), packs, path_families };
  const bytes = serializeCatalog(catalog);
  const errors = schemaErrors(validators.catalog, catalog, "catalog.json");
  if (errors.length > 0) throw new PackCliError(errors);

  return { catalog, archives, bytes };
}

export function readCanonicalCatalog(file: string): { catalog: Catalog; bytes: Buffer } {
  let bytes: Buffer;
  try {
    bytes = readFileSync(file);
  } catch (error) {
    throw new PackCliError([
      diagnostic("IO_ERROR", error instanceof Error ? error.message : String(error), { file }),
    ]);
  }

  let value: unknown;
  try {
    value = JSON.parse(bytes.toString("utf8"));
  } catch (error) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", error instanceof Error ? error.message : String(error), {
        file,
      }),
    ]);
  }

  const errors = schemaErrors(loadValidators().catalog, value, file);
  if (errors.length > 0) throw new PackCliError(errors);
  const catalog = value as Catalog;
  if (!serializeCatalog(catalog).equals(bytes)) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "Catalog is not canonically serialized", { file }),
    ]);
  }
  return { catalog, bytes };
}

function collectPackFiles(packDir: string): ZipEntry[] {
  const root = resolve(packDir);
  const entries: ZipEntry[] = [];

  const walk = (dir: string) => {
    const children = readdirSync(dir, { withFileTypes: true }).sort((a, b) =>
      compareStrings(a.name, b.name),
    );
    for (const child of children) {
      const full = join(dir, child.name);
      const stats = lstatSync(full);
      if (child.isSymbolicLink() || stats.isSymbolicLink()) continue;
      if (stats.isDirectory()) {
        walk(full);
        continue;
      }
      if (!stats.isFile()) continue;
      const name = relativePath(root, full);
      if (name.split("/").includes("solution")) continue;
      const data = readFileSync(full);
      entries.push({
        name,
        data:
          name === "mission.yaml" || name.endsWith("/mission.yaml")
            ? publishMission(data, full)
            : data,
      });
    }
  };

  walk(root);
  return entries.sort((a, b) => compareStrings(a.name, b.name));
}

function publishMission(data: Buffer, file: string): Buffer {
  let value: unknown;
  try {
    value = parse(data.toString("utf8"));
  } catch (error) {
    throw new PackCliError([
      diagnostic("YAML_PARSE_ERROR", error instanceof Error ? error.message : String(error), {
        file,
      }),
    ]);
  }
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "mission.yaml must contain an object", { file }),
    ]);
  }
  const build = (value as Record<string, unknown>).build;
  if (build && typeof build === "object" && !Array.isArray(build)) {
    delete (build as Record<string, unknown>).solution;
  }
  return Buffer.from(stringify(value), "utf8");
}

function relativePath(root: string, full: string): string {
  const rel = relative(root, full);
  if (
    !rel ||
    isAbsolute(rel) ||
    rel.startsWith("..") ||
    /^[A-Za-z]:/.test(rel) ||
    !isSafeRelativePath(rel)
  ) {
    throw new PackCliError([diagnostic("UNSAFE_PATH", `Unsafe pack file path: ${rel || full}`)]);
  }
  return rel.split(sep).join("/");
}

function readCatalogVersion(root: string): number {
  const file = join(root, "paths.yaml");
  if (!existsSync(file)) return 1;
  const { value, diagnostics } = readYamlFile(file);
  if (diagnostics.length > 0) throw new PackCliError(diagnostics);
  if (!value || typeof value !== "object" || Array.isArray(value)) return 1;
  const raw = (value as Record<string, unknown>).catalog_version;
  if (raw === undefined) return 1;
  if (typeof raw !== "number" || !Number.isInteger(raw) || raw < 1) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "paths.yaml catalog_version must be an integer >= 1", {
        file,
      }),
    ]);
  }
  return raw;
}

function readPathFamilies(root: string): CatalogPathFamily[] {
  const file = join(root, "paths.yaml");
  if (!existsSync(file)) return [];
  const { value, diagnostics } = readYamlFile(file);
  if (diagnostics.length > 0) throw new PackCliError(diagnostics);
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "paths.yaml must contain an object", { file }),
    ]);
  }
  const raw = (value as Record<string, unknown>).path_families;
  if (raw === undefined) return [];
  if (!Array.isArray(raw)) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "path_families must be an array", { file }),
    ]);
  }
  return raw.map((item, index) => readPathFamily(item, file, index));
}

function readPathFamily(value: unknown, file: string, index: number): CatalogPathFamily {
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", `Path family ${index} must be an object`, { file }),
    ]);
  }
  const record = value as Record<string, unknown>;
  const id = requiredString(record.id, file, `path family ${index} id`);
  const displayName = requiredString(record.display_name, file, `path family ${id} display name`);
  const availability = record.availability;
  if (availability !== "available" && availability !== "coming_later") {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", `Invalid availability for path family ${id}`, { file }),
    ]);
  }
  const domains = requiredArray(record.domains, file, `path family ${id} domains`).map(
    (domain, domainIndex) => {
      if (!domain || typeof domain !== "object" || Array.isArray(domain)) {
        throw new PackCliError([
          diagnostic("CATALOG_INVALID", `Domain ${domainIndex} must be an object`, { file }),
        ]);
      }
      const entry = domain as Record<string, unknown>;
      return {
        id: requiredString(entry.id, file, `domain ${domainIndex} id`),
        display_name: requiredString(
          entry.display_name,
          file,
          `domain ${domainIndex} display name`,
        ),
        pack_id: requiredString(entry.pack_id, file, `domain ${domainIndex} pack id`),
      } satisfies CatalogDomain;
    },
  );
  const specializations = requiredArray(
    record.specializations,
    file,
    `path family ${id} specializations`,
  ).map((specialization, specializationIndex) => {
    if (!specialization || typeof specialization !== "object" || Array.isArray(specialization)) {
      throw new PackCliError([
        diagnostic("CATALOG_INVALID", `Specialization ${specializationIndex} must be an object`, {
          file,
        }),
      ]);
    }
    const entry = specialization as Record<string, unknown>;
    return {
      id: requiredString(entry.id, file, `specialization ${specializationIndex} id`),
      display_name: requiredString(
        entry.display_name,
        file,
        `specialization ${specializationIndex} display name`,
      ),
      pack_id: requiredString(entry.pack_id, file, `specialization ${specializationIndex} pack id`),
      domain_ids: requiredArray(
        entry.domain_ids,
        file,
        `specialization ${specializationIndex} domain ids`,
      ).map((domainId) => requiredString(domainId, file, "domain id")),
      bands: requiredArray(entry.bands, file, `specialization ${specializationIndex} bands`).map(
        (band) => requiredBand(band, file),
      ),
      required_capabilities: requiredArray(
        entry.required_capabilities,
        file,
        `specialization ${specializationIndex} required capabilities`,
      ).map((capability) => requiredString(capability, file, "required capability")),
    } satisfies CatalogSpecialization;
  });
  return { id, display_name: displayName, availability, domains, specializations };
}

function requiredString(value: unknown, file: string, label: string): string {
  if (typeof value !== "string" || value.length === 0) {
    throw new PackCliError([diagnostic("CATALOG_INVALID", `Invalid ${label}`, { file })]);
  }
  return value;
}

function requiredBand(value: unknown, file: string): ExperienceBand {
  const band = requiredString(value, file, "experience band");
  const bands: ExperienceBand[] = ["foundation", "entry", "practitioner", "advanced"];
  if (!bands.includes(band as ExperienceBand)) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", `Invalid experience band: ${band}`, { file }),
    ]);
  }
  return band as ExperienceBand;
}

function requiredArray(value: unknown, file: string, label: string): unknown[] {
  if (!Array.isArray(value)) {
    throw new PackCliError([diagnostic("CATALOG_INVALID", `${label} must be an array`, { file })]);
  }
  return value;
}

function readPackManifest(
  file: string,
  validate: ReturnType<typeof loadValidators>["pack"],
): PackManifest {
  const { value, diagnostics } = readYamlFile(file);
  if (diagnostics.length > 0) throw new PackCliError(diagnostics);
  if (!value || typeof value !== "object") {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "pack.yaml must contain an object", { file }),
    ]);
  }
  const errors = schemaErrors(validate, value, file);
  if (errors.length > 0) throw new PackCliError(errors);

  const doc = value as Record<string, unknown>;
  if (
    typeof doc.id !== "string" ||
    typeof doc.type !== "string" ||
    typeof doc.version !== "string" ||
    typeof doc.min_app_version !== "string" ||
    !doc.dependencies ||
    typeof doc.dependencies !== "object" ||
    Array.isArray(doc.dependencies)
  ) {
    throw new PackCliError([
      diagnostic("CATALOG_INVALID", "pack.yaml is missing catalog fields", { file }),
    ]);
  }

  const dependencies: Record<string, string> = {};
  for (const [name, range] of Object.entries(doc.dependencies)) {
    if (typeof range !== "string") {
      throw new PackCliError([
        diagnostic("CATALOG_INVALID", `Invalid dependency range: ${name}`, { file }),
      ]);
    }
    dependencies[name] = range;
  }

  const display_name =
    typeof doc.display_name === "string" && doc.display_name.length > 0
      ? doc.display_name
      : undefined;
  const neutral = doc.neutral === true;
  const provides = Array.isArray(doc.provides)
    ? doc.provides.filter((value): value is string => typeof value === "string" && value.length > 0)
    : [];
  return {
    id: doc.id,
    type: doc.type as PackType,
    version: doc.version,
    min_app_version: doc.min_app_version,
    dependencies,
    display_name,
    neutral,
    provides,
  };
}

function crc32(data: Buffer): number {
  let checksum = 0xffffffff;
  for (const byte of data) {
    checksum = crcTable[(checksum ^ byte) & 0xff] ^ (checksum >>> 8);
  }
  return (checksum ^ 0xffffffff) >>> 0;
}

function compareStrings(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

function comparePacks(a: CatalogPack, b: CatalogPack): number {
  return compareStrings(a.id, b.id) || compareStrings(a.version, b.version);
}
