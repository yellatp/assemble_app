// Deterministic synthetic sessions dataset generator.
// Re-run with `node generate.mjs` to regenerate sessions.sql and evidence/null_sample.csv.
// Synthetic data only — no real visitors or sessions.
import { writeFileSync } from "node:fs";

const SEED = 20260102;
let state = SEED >>> 0;
function rand() {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

const SESSION_COUNT = 240;
const CHANNELS = ["paid", "organic", "referral"];
const rows = [];
for (let i = 0; i < SESSION_COUNT; i++) {
  const id = `S-${String(i + 1).padStart(4, "0")}`;
  const channel = CHANNELS[Math.floor(rand() * CHANNELS.length)];
  // Planted flaw: converted is NULL for ~10% of rows (tracking lost).
  const converted = i % 10 < 3 ? 1 : i % 10 === 9 ? "NULL" : 0;
  rows.push({ id, channel, converted });
}

const values = rows
  .map((r) => `('${r.id}', '${r.channel}', ${r.converted})`)
  .join(",\n  ");
writeFileSync(
  new URL("./sessions.sql", import.meta.url),
  `CREATE TABLE sessions (session_id TEXT PRIMARY KEY, channel TEXT, converted INTEGER);\nINSERT INTO sessions VALUES\n  ${values};\n`,
);

const sample = rows.filter((r) => r.converted === "NULL").slice(0, 6).map((r) => `${r.id},${r.channel},`).join("\n");
writeFileSync(
  new URL("../evidence/null_sample.csv", import.meta.url),
  `session_id,channel,converted\n${sample}\n`,
);

const converted = rows.filter((r) => r.converted === 1).length;
const nulls = rows.filter((r) => r.converted === "NULL").length;
const total = rows.length;
const trueRate = converted / total;
const buggyRate = converted / (total - nulls);
console.log(`total=${total} converted=${converted} nulls=${nulls} true_rate=${trueRate.toFixed(6)} buggy_avg=${buggyRate.toFixed(6)}`);
