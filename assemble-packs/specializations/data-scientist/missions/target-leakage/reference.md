# Reference answer

`engagement_score` equals `converted` for every row, so thresholding it predicts the target
perfectly on the holdout (accuracy 1.0). `age` and `income` are unrelated and score far below
1.0. The 99.9% accuracy is target leakage, not real skill.
