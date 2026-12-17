# Synthetic admissions dataset (Simpson's paradox)

Deterministic synthetic data for the `simpsons-paradox` mission. No real applicants are present.

- `admissions.csv` — 600 applicants, columns `applicant_id`, `department`, `gender`, `admitted`.
- `generate.mjs` — regenerates the CSV. Run `node generate.mjs`.

Generation rule (fixed seed `20260203`):

- Department A (easier): 200 men (70% admitted) + 100 women (75% admitted).
- Department B (harder): 100 men (30% admitted) + 200 women (35% admitted).

The planted flaw: women are admitted at a higher rate in *both* departments, yet the overall male
rate is higher because more women apply to the harder department — Simpson's paradox.
