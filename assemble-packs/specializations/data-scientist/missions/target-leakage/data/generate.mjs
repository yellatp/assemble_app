// Deterministic synthetic leads generator.
// Re-run with `node generate.mjs` to regenerate leads.csv.
// Synthetic data only — no real leads.
import { writeFileSync } from "node:fs";

const SEED = 20260202;
const TOTAL = 300;
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const converted = i % 3 === 0 ? 1 : 0; // ~33% convert
  const age = 20 + (i % 40); // 20-59, unrelated to converted
  const income = 30000 + (i % 90000); // unrelated to converted
  // Planted leak: engagement_score is an exact copy of the target.
  const engagementScore = converted;
  rows.push({
    id: `L-${String(i + 1).padStart(4, "0")}`,
    age,
    income,
    engagement_score: engagementScore,
    converted,
  });
}

const header = "lead_id,age,income,engagement_score,converted";
const body = rows
  .map((r) => `${r.id},${r.age},${r.income},${r.engagement_score},${r.converted}`)
  .join("\n");
writeFileSync(new URL("./leads.csv", import.meta.url), `${header}\n${body}\n`);

const converted = rows.filter((r) => r.converted === 1).length;
console.log(`SEED=${SEED} total=${rows.length} converted=${converted} rate=${(converted / rows.length).toFixed(4)}`);
