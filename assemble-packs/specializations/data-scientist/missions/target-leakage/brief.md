# Brief: Find the leaked target

Business question: is the model really 99.9% good, or is something leaking?

Audience: the ML team, who will decide whether to trust the model.

Constraints: evaluate each feature on a holdout split, not the training rows. Use the synthetic
dataset only.

A model reports near-perfect accuracy and points to `engagement_score` as its top feature
(`evidence/model_report.md`). Write `holdout_accuracy(feature)` that predicts `converted` by
thresholding a feature on a 70/30 split, and use it to find the leak.
