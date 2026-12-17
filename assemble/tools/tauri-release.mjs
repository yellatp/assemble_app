// Runs `tauri build` with the release config (signed updater artifacts) and,
// when a fork has generated a local signing key, merges the gitignored
// tauri.signing.local.json override and points the build at that key.
//
// The official CI path (release.yml) bypasses this wrapper and passes
// `--config tauri.release.conf.json` directly, signing with the secret key.
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const appDir = resolve(dirname(fileURLToPath(import.meta.url)), "../app");
const args = ["tauri", "build", "--config", "src-tauri/tauri.release.conf.json"];

const localConfig = join(appDir, "src-tauri", "tauri.signing.local.json");
if (existsSync(localConfig)) {
  args.push("--config", "src-tauri/tauri.signing.local.json");
}

const keyPath =
  process.env.ASSEMBLE_SIGNING_KEY_PATH ?? join(homedir(), ".assemble", "dev", "tauri-updater.key");
if (!process.env.TAURI_SIGNING_PRIVATE_KEY && existsSync(keyPath)) {
  process.env.TAURI_SIGNING_PRIVATE_KEY = keyPath;
}

const result =
  process.platform === "win32"
    ? spawnSync("cmd", ["/c", "npx", ...args], { cwd: appDir, stdio: "inherit" })
    : spawnSync("npx", args, { cwd: appDir, stdio: "inherit" });
process.exit(result.status ?? 1);
