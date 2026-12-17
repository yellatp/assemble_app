# data-analyst

Data Analyst path (role `analytics.data-analyst`). Five entry-level missions build SQL,
aggregation, statistical reasoning, visualization and business communication:

1. `debug-duplicate-join` (DEBUG) — a join duplicates rows and doubles revenue.
2. `conversion-denominator` (ANALYZE) — AVG over NULLs gives the wrong denominator.
3. `outliers-mix` (ANALYZE) — outliers and a customer-mix shift distort the average.
4. `churn-metric` (DESIGN) — choose a churn metric and fix a misleading axis.
5. `campaign-proof` (RESPOND) — answer honestly whether a campaign worked from limited data.

Each mission ships a synthetic dataset, a seeded generator (`data/generate.mjs`), and a planted
flaw the learner must find and fix.
