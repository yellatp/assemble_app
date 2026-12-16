import { Buffer } from "node:buffer";
import { createPrivateKey, sign, type KeyObject } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { readCanonicalCatalog } from "./catalog.ts";
import { PackCliError, diagnostic } from "./diagnostics.ts";

export const PRIVATE_KEY_ENV = "ASSEMBLE_TEST_PRIVATE_KEY_PEM";

export function loadPrivateKey(env: NodeJS.ProcessEnv = process.env): KeyObject {
  const pem = env[PRIVATE_KEY_ENV];
  if (!pem) {
    throw new PackCliError([diagnostic("SIGNING_FAILED", `${PRIVATE_KEY_ENV} is not set`)]);
  }
  try {
    const key = createPrivateKey(pem);
    if (key.asymmetricKeyType !== "ed25519") {
      throw new Error("private key must be Ed25519");
    }
    return key;
  } catch (error) {
    throw new PackCliError([
      diagnostic(
        "SIGNING_FAILED",
        `Invalid ${PRIVATE_KEY_ENV}: ${error instanceof Error ? error.message : String(error)}`,
      ),
    ]);
  }
}

export function signBytes(bytes: Buffer, key: KeyObject): string {
  return sign(null, bytes, key).toString("hex");
}

export function signCatalogFile(
  catalogFile: string,
  output: string,
  env: NodeJS.ProcessEnv = process.env,
): string {
  const { bytes } = readCanonicalCatalog(catalogFile);
  const signature = signBytes(bytes, loadPrivateKey(env));
  mkdirSync(dirname(output), { recursive: true });
  writeFileSync(output, signature, "utf8");
  return signature;
}
