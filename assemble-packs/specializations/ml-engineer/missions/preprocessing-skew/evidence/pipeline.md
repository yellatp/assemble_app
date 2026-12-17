Training scaled income by dividing by 100000.
Training scaled credit_score by dividing by 800.
The model approves when 0.6*income_scaled + 0.4*score_scaled >= 0.6.
The serving pipeline passes the raw, unscaled income and credit_score.
