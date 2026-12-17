// Deterministic synthetic subscriptions dataset generator.
// Re-run with `node generate.mjs` to regenerate subscriptions.sql.
// Synthetic data only — no real subscriptions or customers.
import { writeFileSync } from "node:fs";

const SEED = 20260104;
let state = SEED >>> 0;
function rand() {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

const TOTAL = 300;
const COHORTS = ["2026-01", "2026-02", "2026-03", "2026-04", "2026-05", "2026-06"];
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const id = `SUB-${String(i + 1).padStart(4, "0")}`;
  const cohort = COHORTS[i % COHORTS.length];
  const status = i % 20 < 3 ? "cancelled" : "active";
  const fee = Math.round((10 + rand() * 90) * 100) / 100;
  rows.push({ id, cohort, status, fee });
}

const values = rows
  .map((r) => `('${r.id}', '${r.cohort}', '${r.status}', ${r.fee})`)
  .join(",\n  ");
writeFileSync(
  new URL("./subscriptions.sql", import.meta.url),
  `CREATE TABLE subscriptions (subscription_id TEXT PRIMARY KEY, cohort_month TEXT, status TEXT, monthly_fee REAL);\nINSERT INTO subscriptions VALUES\n  ${values};\n`,
);

const cancelled = rows.filter((r) => r.status === "cancelled").length;
console.log(`total=${rows.length} cancelled=${cancelled} churn_rate=${(cancelled / rows.length).toFixed(6)}`);
