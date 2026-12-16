import { Buffer } from "node:buffer";
import { createHash, generateKeyPairSync, verify } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { stringify } from "yaml";
import type { Catalog } from "@assemble/schemas";
import { buildCatalog, createZip, serializeCatalog } from "../src/catalog.ts";
import { PackCliError } from "../src/diagnostics.ts";
import { main } from "../src/main.ts";
import { loadValidators, schemaErrors } from "../src/schema.ts";
import { loadPrivateKey, PRIVATE_KEY_ENV, signBytes, signCatalogFile } from "../src/sign.ts";

const tempRoots: string[] = [];
const originalKey = process.env[PRIVATE_KEY_ENV];
const baseUrl = "https://example.test/packs/";

afterEach(() => {
  if (originalKey === undefined) delete process.env[PRIVATE_KEY_ENV];
  else process.env[PRIVATE_KEY_ENV] = originalKey;
  while (tempRoots.length > 0) {
    const root = tempRoots.pop();
    if (root) rmSync(root, { recursive: true, force: true });
  }
  vi.restoreAllMocks();
});

function makeTemp(): string {
  const root = mkdtempSync(join(tmpdir(), "assemble-catalog-"));
  tempRoots.push(root);
  return root;
}

function writePack(root: string, dir: string, id: string, dependencies: Record<string, string>) {
  const packDir = join(root, dir);
  mkdirSync(packDir, { recursive: true });
  writeFileSync(
    join(packDir, "pack.yaml"),
    stringify({
      id,
      type: "foundation",
      version: "1.0.0",
      min_app_version: "0.1.0",
      dependencies,
    }),
    "utf8",
  );
  writeFileSync(join(packDir, "data.txt"), `${id}\n`, "utf8");
}

function writeSource(): string {
  const root = makeTemp();
  writePack(root, "z-pack", "zeta.core", { lower: "^1.0", upper: "^2.0" });
  writePack(root, "a-pack", "alpha.core", {});
  return root;
}

function writePaths(root: string) {
  writeFileSync(
    join(root, "paths.yaml"),
    stringify({
      path_families: [
        {
          id: "fixture.path",
          display_name: "Fixture Path",
          availability: "available",
          domains: [
            {
              id: "fixture.domain",
              display_name: "Fixture Domain",
              pack_id: "domain.fixture",
            },
          ],
          specializations: [
            {
              id: "fixture.specialization",
              display_name: "Fixture Specialization",
              pack_id: "zeta.core",
              domain_ids: ["fixture.domain"],
              bands: ["entry"],
              required_capabilities: ["fixture.capability"],
            },
          ],
        },
        {
          id: "fixture.later",
          display_name: "Fixture Later",
          availability: "coming_later",
          domains: [],
          specializations: [],
        },
      ],
    }),
    "utf8",
  );
}

function makeKey() {
  return generateKeyPairSync("ed25519");
}

describe("catalog build", () => {
  it("builds a schema-valid catalog with correct checksums and URLs", () => {
    const build = buildCatalog(writeSource(), baseUrl);
    expect(schemaErrors(loadValidators().catalog, build.catalog, "catalog.json")).toEqual([]);
    expect(build.catalog.packs.map((pack) => pack.id)).toEqual(["alpha.core", "zeta.core"]);

    const archives = new Map(build.archives.map((archive) => [archive.filename, archive.data]));
    for (const pack of build.catalog.packs) {
      const filename = `${pack.id}-${pack.version}.zip`;
      const data = archives.get(filename);
      expect(data).toBeDefined();
      if (!data) continue;
      expect(pack.url).toBe(`${baseUrl}${encodeURIComponent(filename)}`);
      expect(pack.sha256).toBe(createHash("sha256").update(data).digest("hex"));
      expect(pack.size_bytes).toBe(data.length);
      expect(pack.sha256).toMatch(/^[0-9a-f]{64}$/);
    }
  });

  it("includes signed path families and pack metadata", () => {
    const root = writeSource();
    writeFileSync(
      join(root, "z-pack", "pack.yaml"),
      stringify({
        id: "zeta.core",
        type: "foundation",
        version: "1.0.0",
        min_app_version: "0.1.0",
        dependencies: { lower: "^1.0", upper: "^2.0" },
        display_name: "Zeta Foundations",
        neutral: true,
        provides: ["fixture.capability"],
      }),
      "utf8",
    );
    writePaths(root);

    const build = buildCatalog(root, baseUrl);
    expect(schemaErrors(loadValidators().catalog, build.catalog, "catalog.json")).toEqual([]);
    expect(build.catalog.path_families?.map((family) => family.id)).toEqual([
      "fixture.path",
      "fixture.later",
    ]);
    expect(build.catalog.packs.find((pack) => pack.id === "zeta.core")).toMatchObject({
      display_name: "Zeta Foundations",
      neutral: true,
      provides: ["fixture.capability"],
    });
    expect(
      build.catalog.packs.find((pack) => pack.id === "alpha.core")?.display_name,
    ).toBeUndefined();
  });

  it("serializes catalog bytes deterministically", () => {
    const source = writeSource();
    const first = buildCatalog(source, baseUrl);
    const second = buildCatalog(source, baseUrl);
    expect(first.bytes.equals(second.bytes)).toBe(true);

    const parsed = JSON.parse(first.bytes.toString("utf8")) as Catalog;
    const pack = parsed.packs[0];
    const reordered: Catalog = {
      packs: [
        {
          size_bytes: pack.size_bytes,
          sha256: pack.sha256,
          url: pack.url,
          dependencies: Object.fromEntries(Object.entries(pack.dependencies).reverse()),
          min_app_version: pack.min_app_version,
          version: pack.version,
          type: pack.type,
          id: pack.id,
        },
        ...parsed.packs.slice(1),
      ],
      catalog_version: parsed.catalog_version,
    };
    expect(serializeCatalog(reordered).toString("utf8")).toBe(first.bytes.toString("utf8"));
  });

  it("writes deterministic stored ZIP entries", () => {
    const forward = createZip([
      { name: "b.txt", data: Buffer.from("b", "utf8") },
      { name: "a.txt", data: Buffer.from("a", "utf8") },
    ]);
    const reverse = createZip([
      { name: "a.txt", data: Buffer.from("a", "utf8") },
      { name: "b.txt", data: Buffer.from("b", "utf8") },
    ]);
    expect(forward.equals(reverse)).toBe(true);
    expect(forward.subarray(0, 4).toString("hex")).toBe("504b0304");
    expect(forward.includes(Buffer.from("a.txt", "utf8"))).toBe(true);
  });

  it("rejects unsafe and absolute ZIP entry names", () => {
    expect(() => createZip([{ name: "../escape.txt", data: Buffer.from("x") }])).toThrow(
      /UNSAFE_PATH/,
    );
    expect(() => createZip([{ name: "/etc/passwd", data: Buffer.from("x") }])).toThrow(
      /UNSAFE_PATH/,
    );
    expect(() => createZip([{ name: "C:\\Windows\\system.ini", data: Buffer.from("x") }])).toThrow(
      /UNSAFE_PATH/,
    );
  });
});

describe("catalog signing", () => {
  it("signs canonical bytes with an in-test Ed25519 key", () => {
    const { publicKey, privateKey } = makeKey();
    const pem = privateKey.export({ format: "pem", type: "pkcs8" }) as string;
    const build = buildCatalog(writeSource(), baseUrl);
    const signature = signBytes(build.bytes, loadPrivateKey({ [PRIVATE_KEY_ENV]: pem }));
    expect(signature).toMatch(/^[0-9a-f]{128}$/);
    expect(verify(null, build.bytes, publicKey, Buffer.from(signature, "hex"))).toBe(true);
  });

  it("signs an existing canonical catalog file and rejects noncanonical bytes", () => {
    const { publicKey, privateKey } = makeKey();
    const pem = privateKey.export({ format: "pem", type: "pkcs8" }) as string;
    const build = buildCatalog(writeSource(), baseUrl);
    const dir = makeTemp();
    const catalogFile = join(dir, "catalog.json");
    const signatureFile = join(dir, "catalog.sig");
    writeFileSync(catalogFile, build.bytes);
    process.env[PRIVATE_KEY_ENV] = pem;

    const signature = signCatalogFile(catalogFile, signatureFile);
    expect(
      verify(null, build.bytes, publicKey, Buffer.from(readFileSync(signatureFile, "utf8"), "hex")),
    ).toBe(true);
    expect(signature).toMatch(/^[0-9a-f]{128}$/);

    writeFileSync(catalogFile, `${build.bytes.toString("utf8")} `);
    expect(() => signCatalogFile(catalogFile, signatureFile)).toThrow(PackCliError);
  });

  it("reads the private key only from the environment", () => {
    expect(() => loadPrivateKey({})).toThrow(/ASSEMBLE_TEST_PRIVATE_KEY_PEM is not set/);
  });
});

describe("CLI dispatch", () => {
  it("publishes and signs with clear usage and failure codes", async () => {
    const { publicKey, privateKey } = makeKey();
    const pem = privateKey.export({ format: "pem", type: "pkcs8" }) as string;
    process.env[PRIVATE_KEY_ENV] = pem;
    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation(() => {});

    const source = writeSource();
    const out = join(makeTemp(), "release");
    expect(await main(["publish", source, out, "--base-url", baseUrl])).toBe(0);
    expect(existsSync(join(out, "catalog.json"))).toBe(true);
    expect(existsSync(join(out, "catalog.sig"))).toBe(true);
    expect(existsSync(join(out, "alpha.core-1.0.0.zip"))).toBe(true);

    const catalogBytes = readFileSync(join(out, "catalog.json"));
    const signature = readFileSync(join(out, "catalog.sig"), "utf8");
    expect(verify(null, catalogBytes, publicKey, Buffer.from(signature, "hex"))).toBe(true);

    expect(
      await main(["sign", join(out, "catalog.json"), "--output", join(out, "catalog.sig")]),
    ).toBe(0);
    expect(await main(["publish", source, out])).toBe(2);
    expect(await main(["unknown"])).toBe(2);

    delete process.env[PRIVATE_KEY_ENV];
    const failedOut = join(makeTemp(), "failed");
    expect(await main(["publish", source, failedOut, "--base-url", baseUrl])).toBe(1);
    expect(existsSync(join(failedOut, "catalog.json"))).toBe(false);
  });
});
