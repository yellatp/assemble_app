# Synthetic subscriptions dataset

Deterministic synthetic data for the `churn-metric` mission. No real subscriptions or customers
are present.

- `subscriptions.sql` — 300 subscriptions, columns `subscription_id`, `cohort_month`, `status`,
  `monthly_fee`.
- `generate.mjs` — regenerates the SQL seed. Run `node generate.mjs`.

Generation rule (fixed seed `20260104`, mulberry32 PRNG):

- `subscription_id` = `SUB-0001` … `SUB-0300`.
- `cohort_month` = one of `2026-01` … `2026-06` (50 each).
- `status` = `cancelled` for 15% of rows, `active` otherwise.
- `monthly_fee` = a value in `10.00 … 100.00`.
