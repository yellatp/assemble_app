// Deterministic synthetic loans generator (imbalanced classes).
// Re-run with `node generate.mjs` to regenerate loans.csv.
// Synthetic data only — no real loans.
import { writeFileSync } from "node:fs";

const SEED = 20260205;
const TOTAL = 400;
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const defaulted = i % 10 === 0 ? 1 : 0; // 10% default, 90% not
  const income = 30000 + (i % 70000);
  const creditScore = 500 + (i % 300);
  rows.push({ id: `LN-${String(i + 1).padStart(4, "0")}`, income, credit_score: creditScore, defaulted });
}

const header = "loan_id,income,credit_score,defaulted";
const body = rows.map((r) => `${r.id},${r.income},${r.credit_score},${r.defaulted}`).join("\n");
writeFileSync(new URL("./loans.csv", import.meta.url), `${header}\n${body}\n`);

const defaults = rows.filter((r) => r.defaulted === 1).length;
console.log(`SEED=${SEED} total=${rows.length} defaults=${defaults} rate=${(defaults / rows.length).toFixed(2)}`);
