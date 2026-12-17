// Generates a local Tauri updater signing key for self-publishing (forks and
// independent distributions) and writes a gitignored config override that
// points the build at the generated public key. Idempotent: it skips when a key
// already exists.
//
// The official project keeps its private key in GitHub Actions Secrets
// (`TAURI_SIGNING_PRIVATE_KEY`) and its public key committed in tauri.conf.json;
// this script is only for someone distributing their own build. Never commit the
// generated private key.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const appDir = resolve(here, "../app");
const localConfig = join(appDir, "src-tauri", "tauri.signing.local.json");

function option(name) {
  const prefix = `--${name}=`;
  const arg = process.argv.find((value) => value.startsWith(prefix));
  return arg ? arg.slice(prefix.length) : undefined;
}

const keyPath =
  option("key") ??
  process.env.ASSEMBLE_SIGNING_KEY_PATH ??
  join(homedir(), ".assemble", "dev", "tauri-updater.key");
const pubPath = `${keyPath}.pub`;
const endpoint = option("endpoint");

if (existsSync(keyPath)) {
  console.log(`Signing key already exists: ${keyPath}`);
  console.log("Nothing to do. The build will use it via tauri:build:release.");
  process.exit(0);
}

mkdirSync(dirname(keyPath), { recursive: true });
const result =
  process.platform === "win32"
    ? spawnSync("cmd", ["/c", "npx", "tauri", "signer", "generate", "-w", keyPath, "--ci"], {
        cwd: appDir,
        stdio: "inherit",
      })
    : spawnSync("npx", ["tauri", "signer", "generate", "-w", keyPath, "--ci"], {
        cwd: appDir,
        stdio: "inherit",
      });
if (result.status !== 0) {
  console.error("Signing key generation failed.");
  process.exit(result.status ?? 1);
}

const pubkey = readFileSync(pubPath, "utf8").trim();
const override = { plugins: { updater: { pubkey } } };
if (endpoint) override.plugins.updater.endpoints = [endpoint];
writeFileSync(localConfig, `${JSON.stringify(override, null, 2)}\n`);

console.log(`\nPrivate key: ${keyPath}  (keep it secret, keep it out of Git)`);
console.log(`Local config override: ${localConfig}`);
if (!endpoint) {
  console.log(
    "Tip: set your updater endpoint with --endpoint=<url>, or edit tauri.signing.local.json.",
  );
}
console.log("Run `npm run tauri:build:release` to sign with this key.");
