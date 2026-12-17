# Synthetic leads dataset

Deterministic synthetic data for the `target-leakage` mission. No real leads are present.

- `leads.csv` — 300 leads, columns `lead_id`, `age`, `income`, `engagement_score`, `converted`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260202`):

- `converted` = `1` for ~33% of rows.
- `age` (20-59) and `income` (30000-119999) are unrelated to `converted`.
- `engagement_score` is planted as an exact copy of `converted` — the target leak.

The planted flaw: a model that uses `engagement_score` predicts the target perfectly, which is
unrealistic and means the target leaked into the features.
