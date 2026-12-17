// Deterministic serving samples generator.
// Re-run with `node generate.mjs` to regenerate serving.csv.
// Synthetic data only — no real applicants.
import { writeFileSync } from "node:fs";

const SEED = 20260304;
const rows = [];
for (let i = 0; i < 8; i++) {
  const income = 20000 + i * 10000;
  const creditScore = 400 + i * 50;
  rows.push({ id: `S-${String(i + 1).padStart(2, "0")}`, income, credit_score: creditScore });
}

const header = "sample_id,income,credit_score";
const body = rows.map((r) => `${r.id},${r.income},${r.credit_score}`).join("\n");
writeFileSync(new URL("./serving.csv", import.meta.url), `${header}\n${body}\n`);
console.log(`SEED=${SEED} rows=${rows.length}`);
