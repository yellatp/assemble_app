"""Fit a line y = slope * x + intercept by gradient descent. You write the bodies."""


def mse_gradient(x, y, slope, intercept):
    """Return (d_slope, d_intercept): partial derivatives of mean squared error."""
    raise NotImplementedError


def fit_line_gd(x, y, learning_rate=0.01, epochs=5000):
    """Return (slope, intercept) fitted by gradient descent on mean squared error."""
    raise NotImplementedError


def predict_line(slope, intercept, x):
    """Return the predicted y for each x."""
    raise NotImplementedError
