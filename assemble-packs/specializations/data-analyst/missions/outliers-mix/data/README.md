# Synthetic orders dataset

Deterministic synthetic data for the `outliers-mix` mission. No real orders or customers are
present.

- `orders.sql` — two months of orders, columns `order_id`, `segment`, `amount`, `month`.
- `generate.mjs` — regenerates the SQL seed and `evidence/orders_sample.csv`. Run
  `node generate.mjs`.

Generation rule (fixed seed `20260103`, mulberry32 PRNG):

- `prev`: 200 consumer orders, amount 40-60 (no outliers).
- `curr`: 150 consumer orders (40-60) + 50 enterprise orders (280-320) + 5 consumer outliers
  (4500-5500).

The planted flaws: the current month's average is inflated by both the outliers and the shift
toward enterprise customers, while the median stays close to the previous month.
