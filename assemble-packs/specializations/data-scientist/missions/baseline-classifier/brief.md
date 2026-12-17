# Brief: Build a baseline classifier

Business question: is the model actually useful for catching defaults?

Audience: the credit team, who will use it to flag risky loans.

Constraints: split the data before evaluating; report a metric suited to the rare default class.
Use the synthetic dataset only.

The baseline always predicts "no default" and reports 90% accuracy (`evidence/model_report.md`).
Write `baseline_report()` returning `(accuracy, recall, f1)` of that baseline on a 70/30 split.
