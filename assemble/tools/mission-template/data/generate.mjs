// Deterministic synthetic data generator. Replace with your own flaw.
// Re-run with `node generate.mjs`. Synthetic data only.
import { writeFileSync } from "node:fs";

const SEED = 1; // CHANGE-ME: pick a fixed seed
let state = SEED >>> 0;
function rand() {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

const rows = [];
for (let i = 0; i < 100; i++) {
  rows.push({ id: i + 1, value: Math.round((1 + rand() * 99) * 100) / 100 });
}
const csv = ["id,value", ...rows.map((r) => `${r.id},${r.value}`)].join("\n") + "\n";
writeFileSync(new URL("./sample.csv", import.meta.url), csv);
console.log(`SEED=${SEED} rows=${rows.length}`);
