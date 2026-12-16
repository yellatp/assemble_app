import { spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test } from "vitest";

const here = dirname(fileURLToPath(import.meta.url));
const appRoot = resolve(here, "../..");
const packsRoot = resolve(appRoot, "../assemble-packs");
const packCli = resolve(appRoot, "tools/pack-cli/src/main.ts");

function runPackCli(command: string) {
  return spawnSync(process.execPath, [packCli, command, packsRoot], {
    cwd: appRoot,
    encoding: "utf8",
    timeout: 180000,
  });
}

test("content packs validate end to end", () => {
  const result = runPackCli("validate");
  expect(result.status).toBe(0);
  expect(result.stdout).toContain("validate: ok");
}, 180000);

test("reference solutions pass and starter code fails critical tests end to end", () => {
  const result = runPackCli("verify");
  expect(result.status).toBe(0);
  expect(result.stdout).toContain("verify: ok");
}, 180000);
