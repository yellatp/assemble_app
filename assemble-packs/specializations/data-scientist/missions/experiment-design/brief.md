# Brief: Plan the experiment

Business question: how many subjects do we need to prove the treatment works?

Audience: the experimentation team, who will run the full test.

Constraints: 80% power and a 5% false-positive rate; state the metric and randomisation unit in
your reasoning. Use the synthetic dataset only.

The pilot (`evidence/pilot_summary.md`) observed a 10-point lift. Write `design_summary()`
returning `(control_rate, lift, required_sample_size)` per group.
