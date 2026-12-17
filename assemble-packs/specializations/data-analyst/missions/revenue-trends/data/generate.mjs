// Deterministic synthetic claims dataset generator.
// Re-run with `node generate.mjs` to regenerate claims.csv and claims.sql.
// Synthetic data only — no real customer, patient, or claim information.
import { writeFileSync } from "node:fs";

const total = 500;
const outliers = [60, 70, 80, 90, 100];
const rows = [];
for (let i = 0; i < total; i++) {
  const id = `C-${String(i + 1).padStart(4, "0")}`;
  const processing =
    i >= total - outliers.length ? outliers[i - (total - outliers.length)] : (i % 10) + 1;
  rows.push({ id, processing });
}

const csv = ["claim_id,processing_days", ...rows.map((r) => `${r.id},${r.processing}`)].join("\n") + "\n";
writeFileSync(new URL("./claims.csv", import.meta.url), csv);

const values = rows.map((r) => `('${r.id}', ${r.processing})`).join(",\n  ");
const sql = `CREATE TABLE claims (claim_id TEXT PRIMARY KEY, processing_days INTEGER);\nINSERT INTO claims VALUES\n  ${values};\n`;
writeFileSync(new URL("./claims.sql", import.meta.url), sql);

const days = rows.map((r) => r.processing).sort((a, b) => a - b);
const mean = days.reduce((a, b) => a + b, 0) / days.length;
const median =
  days.length % 2 === 1
    ? days[(days.length - 1) / 2]
    : (days[days.length / 2 - 1] + days[days.length / 2]) / 2;
console.log(`count=${days.length} mean=${mean} median=${median}`);
