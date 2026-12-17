"""Reference solution (withheld from learners)."""


def predict(income, credit_score):
    income_scaled = income / 100000
    score_scaled = credit_score / 800
    decision = 0.6 * income_scaled + 0.4 * score_scaled
    return 1 if decision >= 0.6 else 0
