// Asserts that the app version is declared consistently in the three places it
// must appear (Rust crate, npm package, Tauri bundle config) and is valid
// SemVer. The canonical source is Cargo.toml (exposed at runtime through
// CARGO_PKG_VERSION); the other two must match.
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const appRoot = resolve(here, "../app");

const SEMVER = /^\d+\.\d+\.\d+$/;

function cargoVersion() {
  const text = readFileSync(resolve(appRoot, "src-tauri/Cargo.toml"), "utf8");
  const match = text.match(/^\s*version\s*=\s*"([^"]+)"/m);
  if (!match) throw new Error("Cargo.toml has no [package] version");
  return match[1];
}

function npmVersion() {
  return JSON.parse(readFileSync(resolve(appRoot, "package.json"), "utf8")).version;
}

function tauriVersion() {
  return JSON.parse(readFileSync(resolve(appRoot, "src-tauri/tauri.conf.json"), "utf8")).version;
}

const versions = {
  "Cargo.toml": cargoVersion(),
  "package.json": npmVersion(),
  "tauri.conf.json": tauriVersion(),
};

const distinct = new Set(Object.values(versions));
let failed = false;
for (const [file, version] of Object.entries(versions)) {
  const ok = SEMVER.test(version) && distinct.size === 1;
  console.log(`${ok ? "ok  " : "FAIL"} ${file}: ${version}`);
  if (!ok) failed = true;
}

if (failed) {
  console.error("\ncheck-app-version: version declarations disagree or are not SemVer");
  process.exit(1);
}
console.log(`\ncheck-app-version: ${Object.values(versions)[0]} in all three files`);
