"""Fit one number b to data y. You write the bodies."""


def fit_squared(y):
    """Return the b that minimizes sum((y - b) ** 2)."""
    raise NotImplementedError


def fit_absolute(y):
    """Return a b that minimizes sum(abs(y - b))."""
    raise NotImplementedError


def fit_gradient(y, lr, steps):
    """Minimize mean squared error by gradient descent, starting at b = 0."""
    raise NotImplementedError
