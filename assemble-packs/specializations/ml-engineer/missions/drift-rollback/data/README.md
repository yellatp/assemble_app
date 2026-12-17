# Synthetic monitoring dataset

Deterministic synthetic data for the `drift-rollback` mission. No real production metrics are
present.

- `monitoring.csv` — 30 days, columns `day`, `accuracy`, `drift_score`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260307`):

- Days 1-20: accuracy 0.95, drift 0.10 (stable).
- Days 21-30: accuracy drops to 0.82 while drift rises to 0.65.

The planted flaw: the deployed model's quality is decaying, and the learner must read the drift
evidence and decide what to do.
