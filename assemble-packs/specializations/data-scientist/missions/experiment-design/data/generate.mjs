// Deterministic synthetic pilot experiment generator.
// Re-run with `node generate.mjs` to regenerate pilot.csv.
// Synthetic data only — no real subjects.
import { writeFileSync } from "node:fs";

const SEED = 20260204;
const TOTAL = 100;
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const group = i < 50 ? "control" : "treated";
  // control: 25/50 = 0.50. treated: 30/50 = 0.60 → observed lift 0.10.
  const converted = group === "control" ? (i % 2 === 0 ? 1 : 0) : i % 10 < 6 ? 1 : 0;
  rows.push({ id: `S-${String(i + 1).padStart(3, "0")}`, group, converted });
}

const header = "subject_id,group,converted";
const body = rows.map((r) => `${r.id},${r.group},${r.converted}`).join("\n");
writeFileSync(new URL("./pilot.csv", import.meta.url), `${header}\n${body}\n`);

function rate(group) {
  const g = rows.filter((r) => r.group === group);
  return g.filter((r) => r.converted === 1).length / g.length;
}
const control = rate("control");
const treated = rate("treated");
console.log(`SEED=${SEED} control=${control} treated=${treated} lift=${(treated - control).toFixed(2)}`);
