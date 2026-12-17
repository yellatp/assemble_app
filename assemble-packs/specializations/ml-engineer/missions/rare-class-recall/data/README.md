# Synthetic transactions dataset

Deterministic synthetic data for the `rare-class-recall` mission. No real transactions are present.

- `transactions.csv` — 400 transactions, columns `transaction_id`, `amount`, `score`, `fraud`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260305`):

- `fraud` = `1` for 5% of rows (the rare class).
- `score` = 0.6-0.9 for fraud rows, 0.10-0.25 for normal rows.

The planted flaw: a high decision threshold (0.9) misses most frauds, so accuracy stays high
while recall collapses.
