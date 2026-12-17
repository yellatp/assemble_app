# Synthetic sessions dataset

Deterministic synthetic data for the `conversion-denominator` mission. No real visitors or
sessions are present.

- `sessions.sql` — 240 sessions, columns `session_id`, `channel`, `converted`.
- `generate.mjs` — regenerates the SQL seed and `evidence/null_sample.csv`. Run
  `node generate.mjs`.

Generation rule (fixed seed `20260102`, mulberry32 PRNG):

- `session_id` = `S-0001` … `S-0240`.
- `channel` = one of `paid`, `organic`, `referral`.
- `converted` = `1` for 30% of rows, `0` for 60%, `NULL` for 10% (tracking lost).

The planted flaw: `AVG(converted)` drops the NULL rows, so the reported rate uses a smaller
denominator than the true `conversions / sessions`.
