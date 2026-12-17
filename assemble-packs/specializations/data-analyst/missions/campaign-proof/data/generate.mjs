// Deterministic synthetic campaign dataset generator.
// Re-run with `node generate.mjs` to regenerate campaign.sql and evidence/campaign_counts.csv.
// Synthetic data only — no real subjects or campaigns.
import { writeFileSync } from "node:fs";

const SEED = 20260105;
let state = SEED >>> 0;
function rand() {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

const TOTAL = 60;
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const id = `P-${String(i + 1).padStart(3, "0")}`;
  const group = i < 30 ? "control" : "treated";
  // control: 40% convert; treated: 50% convert. A small, inconclusive gap.
  const threshold = group === "control" ? 4 : 5;
  const converted = i % 10 < threshold ? 1 : 0;
  rows.push({ id, group, converted });
}

const values = rows
  .map((r) => `('${r.id}', '${r.group}', ${r.converted})`)
  .join(",\n  ");
writeFileSync(
  new URL("./campaign.sql", import.meta.url),
  `CREATE TABLE campaign (subject_id TEXT PRIMARY KEY, grp TEXT, converted INTEGER);\nINSERT INTO campaign VALUES\n  ${values};\n`,
);

function rate(group) {
  const groupRows = rows.filter((r) => r.group === group);
  return groupRows.filter((r) => r.converted === 1).length / groupRows.length;
}
const control = rate("control");
const treated = rate("treated");
writeFileSync(
  new URL("../evidence/campaign_counts.csv", import.meta.url),
  `group,subjects,converted\ncontrol,${rows.filter((r) => r.group === "control").length},${rows.filter((r) => r.group === "control" && r.converted === 1).length}\ntreated,${rows.filter((r) => r.group === "treated").length},${rows.filter((r) => r.group === "treated" && r.converted === 1).length}\n`,
);

console.log(`control_rate=${control.toFixed(6)} treated_rate=${treated.toFixed(6)} lift=${(treated - control).toFixed(6)}`);
