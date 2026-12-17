# Brief: Decide what to do about the drift

Business question: the deployed model's quality is dropping — what should we do?

Audience: the MLOps lead, who owns the deployed model.

Constraints: read the drift evidence before acting; do not roll back or retrain blindly. Use the
synthetic dataset only.

The monitoring report (`evidence/monitoring_report.md`) shows accuracy falling while drift rises.
Write `drift_summary()` returning `(current_accuracy, drift_score, accuracy_drop)`, then decide
whether to investigate, retrain, or roll back.
