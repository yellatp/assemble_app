# data-scientist

Data Scientist path (role `data-science.data-scientist`). Five entry-level missions build
statistical modeling, experimentation and machine-learning judgment using the Python standard
library only:

1. `ab-peeking` (ANALYZE) — an early-stopped A/B test looks significant.
2. `target-leakage` (DEBUG) — a feature copies the target and gives an unrealistically good model.
3. `simpsons-paradox` (ANALYZE) — the overall conclusion reverses across departments.
4. `experiment-design` (DESIGN) — plan the metric, randomisation unit and sample size.
5. `baseline-classifier` (BUILD) — a correct split and a metric suited to imbalanced classes.

Each mission ships a synthetic dataset, a seeded generator (`data/generate.mjs`), and a planted
flaw the learner must find and fix.
