// Deterministic synthetic A/B experiment generator.
// Re-run with `node generate.mjs` to regenerate experiment.csv.
// Synthetic data only — no real subjects.
import { writeFileSync } from "node:fs";

const SEED = 20260201;
const TOTAL = 400;
const rows = [];
for (let i = 0; i < TOTAL; i++) {
  const group = i < 200 ? "control" : "treated";
  // control: 100/200 convert (0.50). treated: 102/200 convert (0.51) — a tiny lift.
  const converted =
    group === "control"
      ? i % 2 === 0
        ? 1
        : 0
      : i % 2 === 0 || i === 201 || i === 203
        ? 1
        : 0;
  const day = (i % 14) + 1;
  rows.push({ id: `P-${String(i + 1).padStart(4, "0")}`, group, converted, day });
}

const header = "subject_id,group,converted,day";
const body = rows.map((r) => `${r.id},${r.group},${r.converted},${r.day}`).join("\n");
writeFileSync(new URL("./experiment.csv", import.meta.url), `${header}\n${body}\n`);

function rate(group) {
  const g = rows.filter((r) => r.group === group);
  return g.filter((r) => r.converted === 1).length / g.length;
}
const control = rate("control");
const treated = rate("treated");
console.log(`SEED=${SEED} control=${control} treated=${treated} lift=${(treated - control).toFixed(2)}`);
