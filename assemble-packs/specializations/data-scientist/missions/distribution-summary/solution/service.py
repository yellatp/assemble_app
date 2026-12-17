"""Reference solution (withheld from learners)."""


def summarize(values):
    n = len(values)
    if n == 0:
        return 0, 0.0, 0.0
    mean = sum(values) / n
    variance = sum((value - mean) ** 2 for value in values) / n
    return n, mean, variance
