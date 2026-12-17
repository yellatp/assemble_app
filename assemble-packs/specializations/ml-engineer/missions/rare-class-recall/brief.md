# Brief: Choose the threshold

Business question: does 96% accuracy mean the fraud model is working?

Audience: the fraud operations team, who act on the model's flags.

Constraints: report precision and recall, not accuracy alone; fraud is rare. Use the synthetic
dataset only.

The model reports 96% accuracy at a 0.9 threshold (`evidence/model_report.md`). Write
`evaluate(threshold)` returning `(precision, recall, f1)` and use it to judge the threshold.
