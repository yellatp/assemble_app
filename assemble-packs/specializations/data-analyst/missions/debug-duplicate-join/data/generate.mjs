// Deterministic synthetic revenue dataset generator.
// Re-run with `node generate.mjs` to regenerate orders.sql, attributions.sql and
// evidence/joined_sample.csv. Synthetic data only — no real orders or customers.
import { writeFileSync } from "node:fs";

const SEED = 20260101;

// mulberry32 — a tiny seeded PRNG so every regeneration is byte-identical.
let state = SEED >>> 0;
function rand() {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

const ORDER_COUNT = 120;
const REGIONS = ["north", "south", "east", "west"];
const orders = [];
for (let i = 0; i < ORDER_COUNT; i++) {
  const id = `O-${String(i + 1).padStart(4, "0")}`;
  const customer = `C-${String(1 + Math.floor(rand() * 40)).padStart(3, "0")}`;
  const region = REGIONS[Math.floor(rand() * REGIONS.length)];
  const amount = Math.round((10 + rand() * 490) * 100) / 100;
  orders.push({ id, customer, region, amount });
}

// The planted flaw: every order has exactly two attribution rows, so joining
// orders -> attributions doubles each order's revenue in a naive SUM.
const attributions = [];
for (const order of orders) {
  attributions.push({ id: `A-${order.id}-email`, order_id: order.id, channel: "email" });
  attributions.push({ id: `A-${order.id}-social`, order_id: order.id, channel: "social" });
}

const orderValues = orders
  .map((o) => `('${o.id}', '${o.customer}', '${o.region}', ${o.amount})`)
  .join(",\n  ");
writeFileSync(
  new URL("./orders.sql", import.meta.url),
  `CREATE TABLE orders (order_id TEXT PRIMARY KEY, customer_id TEXT, region TEXT, amount REAL);\nINSERT INTO orders VALUES\n  ${orderValues};\n`,
);

const attrValues = attributions
  .map((a) => `('${a.id}', '${a.order_id}', '${a.channel}')`)
  .join(",\n  ");
writeFileSync(
  new URL("./attributions.sql", import.meta.url),
  `CREATE TABLE attributions (attribution_id TEXT PRIMARY KEY, order_id TEXT, channel TEXT);\nINSERT INTO attributions VALUES\n  ${attrValues};\n`,
);

// A small joined sample so the duplication is visible in the evidence pane.
const sample = orders.slice(0, 6).flatMap((o) => [
  `${o.id},${o.amount},email`,
  `${o.id},${o.amount},social`,
]);
writeFileSync(
  new URL("../evidence/joined_sample.csv", import.meta.url),
  `order_id,amount,channel\n${sample.join("\n")}\n`,
);

const total = orders.reduce((sum, order) => sum + order.amount, 0);
console.log(`orders=${orders.length} true_total=${total.toFixed(2)} doubled=${(total * 2).toFixed(2)}`);
