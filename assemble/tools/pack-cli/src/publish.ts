import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { buildCatalog } from "./catalog.ts";
import { PackCliError, diagnostic, type PackDiagnostic } from "./diagnostics.ts";
import { loadPrivateKey, signBytes } from "./sign.ts";
import { validatePath } from "./validate.ts";
import { verifyPath } from "./verify.ts";

export async function publish(
  source: string,
  out: string,
  baseUrl: string,
  env: NodeJS.ProcessEnv = process.env,
): Promise<void> {
  const root = resolve(source);
  const output = resolve(out);

  const validation = validatePath(root, { published: true });
  if (validation.length > 0) throw new PackCliError(validation);

  let verification: PackDiagnostic[];
  try {
    verification = await verifyPath(root);
  } catch (error) {
    throw new PackCliError([
      diagnostic("VERIFY_FAILED", error instanceof Error ? error.message : String(error), {
        file: root,
      }),
    ]);
  }
  if (verification.length > 0) throw new PackCliError(verification);

  const build = buildCatalog(root, baseUrl);
  const signature = signBytes(build.bytes, loadPrivateKey(env));

  mkdirSync(output, { recursive: true });
  for (const archive of build.archives) {
    writeFileSync(join(output, archive.filename), archive.data);
  }
  writeFileSync(join(output, "catalog.json"), build.bytes);
  writeFileSync(join(output, "catalog.sig"), signature, "utf8");
}
