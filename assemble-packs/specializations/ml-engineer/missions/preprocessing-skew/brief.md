# Brief: Fix the training/serving skew

Business question: why does the model approve the wrong applicants in production?

Audience: the ML platform team, who own the serving pipeline.

Constraints: the model was trained on scaled features; serving must apply the same scaling. Use the
synthetic dataset only.

The pipeline (`evidence/pipeline.md`) shows training scaled the features but serving passes them
raw. Write `predict(income, credit_score)` that applies the training scaling before deciding.
