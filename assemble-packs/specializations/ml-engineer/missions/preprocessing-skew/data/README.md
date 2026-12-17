# Synthetic serving samples

Deterministic synthetic serving samples for the `preprocessing-skew` mission. No real applicants
are present.

- `serving.csv` — 8 raw samples, columns `sample_id`, `income`, `credit_score`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260304`): `income = 20000 + i*10000`, `credit_score = 400 + i*50`.
The samples are raw — the training pipeline scaled these features, but serving does not.
