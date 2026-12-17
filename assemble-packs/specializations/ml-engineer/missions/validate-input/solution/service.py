"""Reference solution (withheld from learners)."""


def validate(data):
    errors = []
    if "income" not in data:
        errors.append("income is missing")
    else:
        income = data["income"]
        if isinstance(income, bool) or not isinstance(income, (int, float)):
            errors.append("income must be a number")
        elif income < 0 or income > 1_000_000:
            errors.append("income is out of range")
    if "credit_score" not in data:
        errors.append("credit_score is missing")
    else:
        score = data["credit_score"]
        if isinstance(score, bool) or not isinstance(score, int):
            errors.append("credit_score must be an integer")
        elif score < 300 or score > 850:
            errors.append("credit_score is out of range")
    return errors
