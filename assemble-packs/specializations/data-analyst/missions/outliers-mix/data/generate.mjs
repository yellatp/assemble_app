// Deterministic synthetic orders dataset generator.
// Re-run with `node generate.mjs` to regenerate orders.sql and evidence/orders_sample.csv.
// Synthetic data only — no real orders or customers.
import { writeFileSync } from "node:fs";

const SEED = 20260103;
let state = SEED >>> 0;
function rand() {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

function money(min, max) {
  return Math.round((min + rand() * (max - min)) * 100) / 100;
}

const rows = [];
let index = 1;
function push(segment, amount, month) {
  const id = `O-${String(index++).padStart(4, "0")}`;
  rows.push({ id, segment, amount, month });
}

// Previous month: 200 consumer orders, amounts 40-60 (no outliers).
for (let i = 0; i < 200; i++) push("consumer", money(40, 60), "prev");

// Current month: a different mix (more enterprise) plus a few outliers.
for (let i = 0; i < 150; i++) push("consumer", money(40, 60), "curr");
for (let i = 0; i < 50; i++) push("enterprise", money(280, 320), "curr");
for (let i = 0; i < 5; i++) push("consumer", money(4500, 5500), "curr");

const values = rows
  .map((r) => `('${r.id}', '${r.segment}', ${r.amount}, '${r.month}')`)
  .join(",\n  ");
writeFileSync(
  new URL("./orders.sql", import.meta.url),
  `CREATE TABLE orders (order_id TEXT PRIMARY KEY, segment TEXT, amount REAL, month TEXT);\nINSERT INTO orders VALUES\n  ${values};\n`,
);

const sample = [
  ...rows.filter((r) => r.month === "prev").slice(0, 3),
  ...rows.filter((r) => r.month === "curr" && r.segment === "enterprise").slice(0, 3),
  ...rows.filter((r) => r.amount > 4000).slice(0, 3),
].map((r) => `${r.id},${r.segment},${r.amount},${r.month}`);
writeFileSync(
  new URL("../evidence/orders_sample.csv", import.meta.url),
  `order_id,segment,amount,month\n${sample.join("\n")}\n`,
);

function stats(month) {
  const values = rows.filter((r) => r.month === month).map((r) => r.amount).sort((a, b) => a - b);
  const n = values.length;
  const mean = values.reduce((a, b) => a + b, 0) / n;
  const median = n % 2 === 1 ? values[(n - 1) / 2] : (values[n / 2 - 1] + values[n / 2]) / 2;
  const range = values[n - 1] - values[0];
  return { count: n, mean: round2(mean), median: round2(median), range: round2(range) };
}
function round2(x) {
  return Math.round(x * 100) / 100;
}

console.log("prev", JSON.stringify(stats("prev")));
console.log("curr", JSON.stringify(stats("curr")));
