"""Reference solution (withheld from learners)."""


def fit_squared(y):
    return sum(y) / len(y)


def fit_absolute(y):
    s = sorted(y)
    n = len(s)
    mid = n // 2
    if n % 2 == 1:
        return s[mid]
    return (s[mid - 1] + s[mid]) / 2


def fit_gradient(y, lr, steps):
    b = 0.0
    n = len(y)
    for _ in range(steps):
        grad = sum(2 * (b - yi) for yi in y) / n
        b -= lr * grad
    return b
