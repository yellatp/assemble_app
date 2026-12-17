# Synthetic A/B experiment dataset

Deterministic synthetic data for the `ab-peeking` mission. No real subjects are present.

- `experiment.csv` — 400 subjects, columns `subject_id`, `group`, `converted`, `day`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260201`):

- `control` (200 subjects): converts for 50% → rate 0.50.
- `treated` (200 subjects): converts for 51% → rate 0.51 (a 1-point lift).

The planted flaw: the test was stopped after an early peek, when a favourable-looking lead was
actually a 1-point difference that is not meaningful.
