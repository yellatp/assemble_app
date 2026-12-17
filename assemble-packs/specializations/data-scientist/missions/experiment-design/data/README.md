# Synthetic pilot experiment dataset

Deterministic synthetic data for the `experiment-design` mission. No real subjects are present.

- `pilot.csv` — 100 subjects, columns `subject_id`, `group`, `converted`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260204`):

- `control` (50 subjects): converts at 50%.
- `treated` (50 subjects): converts at 60% → observed lift 0.10.

The planted flaw: a 100-subject pilot is far too small to detect a 10-point lift with 80% power,
so the learner must compute the required sample size.
