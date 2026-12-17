# Synthetic claims dataset

Deterministic synthetic data for the `revenue-trends` mission. No real customer,
patient, or claim information is present.

- `claims.csv` — 500 rows, columns `claim_id`, `processing_days`.
- `claims.sql` — the same 500 rows as a SQLite seed (`CREATE TABLE` + one `INSERT`).
- `generate.mjs` — regenerates both files. Run `node generate.mjs`.

Generation rule (reproducible):

- `claim_id` = `C-0001` … `C-0500`.
- Rows 1–495: `processing_days = (index % 10) + 1` (values 1–10).
- Rows 496–500: `processing_days = 60, 70, 80, 90, 100` (outliers).

Expected statistics (used by the mission tests):

- count = 500
- mean = 6.22
- median = 5.5
