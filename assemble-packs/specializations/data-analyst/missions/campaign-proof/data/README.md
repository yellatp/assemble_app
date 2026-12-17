# Synthetic campaign dataset

Deterministic synthetic data for the `campaign-proof` mission. No real subjects or campaigns are
present.

- `campaign.sql` — 60 subjects, columns `subject_id`, `grp`, `converted`.
- `generate.mjs` — regenerates the SQL seed and `evidence/campaign_counts.csv`. Run
  `node generate.mjs`.

Generation rule (fixed seed `20260105`, mulberry32 PRNG):

- `subject_id` = `P-001` … `P-060`.
- `grp` = `control` (first 30) or `treated` (last 30).
- `converted` = `1` for 40% of control and 50% of treated — a small, inconclusive gap on a
  limited sample.
