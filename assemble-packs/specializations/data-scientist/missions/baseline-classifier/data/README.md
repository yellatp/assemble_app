# Synthetic loans dataset

Deterministic synthetic data for the `baseline-classifier` mission. No real loans are present.

- `loans.csv` — 400 loans, columns `loan_id`, `income`, `credit_score`, `defaulted`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260205`):

- `defaulted` = `1` for 10% of rows (imbalanced), `0` otherwise.
- `income` (30000-99999) and `credit_score` (500-799) are unrelated to the target.

The planted flaw: a majority-class baseline scores ~90% accuracy while never predicting a default,
so accuracy hides the failure on the rare (and important) class.
