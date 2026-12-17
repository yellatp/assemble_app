// Deterministic synthetic admissions generator (Simpson's paradox).
// Re-run with `node generate.mjs` to regenerate admissions.csv.
// Synthetic data only — no real applicants.
import { writeFileSync } from "node:fs";

const SEED = 20260203;
const rows = [];
let index = 0;
function push(department, gender, admitted) {
  rows.push({ id: `A-${String(++index).padStart(4, "0")}`, department, gender, admitted });
}

// Department A is easier. Department B is harder. Women are admitted at a higher
// rate in both departments, but more women apply to the harder department, so the
// overall male rate is higher than the overall female rate.
for (let i = 0; i < 200; i++) push("A", "male", i % 10 < 7 ? 1 : 0); // 70%
for (let i = 0; i < 100; i++) push("A", "female", i % 4 < 3 ? 1 : 0); // 75%
for (let i = 0; i < 100; i++) push("B", "male", i % 10 < 3 ? 1 : 0); // 30%
for (let i = 0; i < 200; i++) push("B", "female", i % 20 < 7 ? 1 : 0); // 35%

const header = "applicant_id,department,gender,admitted";
const body = rows
  .map((r) => `${r.id},${r.department},${r.gender},${r.admitted}`)
  .join("\n");
writeFileSync(new URL("./admissions.csv", import.meta.url), `${header}\n${body}\n`);

function rate(dept, gender) {
  const g = rows.filter((r) => r.department === dept && r.gender === gender);
  return g.filter((r) => r.admitted === 1).length / g.length;
}
function overall(gender) {
  const g = rows.filter((r) => r.gender === gender);
  return g.filter((r) => r.admitted === 1).length / g.length;
}
console.log(
  `SEED=${SEED} A_male=${rate("A", "male").toFixed(3)} A_female=${rate("A", "female").toFixed(3)} B_male=${rate("B", "male").toFixed(3)} B_female=${rate("B", "female").toFixed(3)} overall_male=${overall("male").toFixed(4)} overall_female=${overall("female").toFixed(4)}`,
);
