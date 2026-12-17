// Deterministic synthetic monitoring generator.
// Re-run with `node generate.mjs` to regenerate monitoring.csv.
// Synthetic data only — no real production metrics.
import { writeFileSync } from "node:fs";

const SEED = 20260307;
const rows = [];
for (let day = 1; day <= 30; day++) {
  // Stable for the first 20 days, then accuracy drops and drift rises.
  const accuracy = day <= 20 ? 0.95 : Math.round((0.95 - (day - 20) * 0.013) * 1000) / 1000;
  const drift = day <= 20 ? 0.1 : Math.round((0.15 + (day - 20) * 0.05) * 1000) / 1000;
  rows.push({ day, accuracy, drift });
}

const header = "day,accuracy,drift_score";
const body = rows.map((r) => `${r.day},${r.accuracy},${r.drift}`).join("\n");
writeFileSync(new URL("./monitoring.csv", import.meta.url), `${header}\n${body}\n`);

const last = rows[rows.length - 1];
const first = rows[0];
console.log(`SEED=${SEED} last_accuracy=${last.accuracy} last_drift=${last.drift} drop=${(first.accuracy - last.accuracy).toFixed(2)}`);
