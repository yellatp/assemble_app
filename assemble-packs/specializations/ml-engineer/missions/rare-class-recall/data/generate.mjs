// Deterministic synthetic transactions generator (rare class).
// Re-run with `node generate.mjs` to regenerate transactions.csv.
// Synthetic data only — no real transactions.
import { writeFileSync } from "node:fs";

const SEED = 20260305;
const TOTAL = 400;
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const fraud = i % 20 === 0 ? 1 : 0; // 5% fraud
  const score = fraud === 1 ? 0.6 + ((Math.floor(i / 20) % 4) * 0.1) : 0.1 + (i % 4) * 0.05;
  const amount = 10 + (i % 990);
  rows.push({ id: `T-${String(i + 1).padStart(4, "0")}`, amount, score, fraud });
}

const header = "transaction_id,amount,score,fraud";
const body = rows.map((r) => `${r.id},${r.amount},${r.score},${r.fraud}`).join("\n");
writeFileSync(new URL("./transactions.csv", import.meta.url), `${header}\n${body}\n`);

const frauds = rows.filter((r) => r.fraud === 1).length;
console.log(`SEED=${SEED} total=${rows.length} fraud=${frauds} rate=${(frauds / rows.length).toFixed(2)}`);
