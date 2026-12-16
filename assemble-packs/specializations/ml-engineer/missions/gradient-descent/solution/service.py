"""Reference solution (withheld from learners)."""


def mse_gradient(x, y, slope, intercept):
    n = len(x)
    d_slope = 0.0
    d_intercept = 0.0
    for xi, yi in zip(x, y):
        error = yi - (slope * xi + intercept)
        d_slope += -2.0 * xi * error
        d_intercept += -2.0 * error
    return d_slope / n, d_intercept / n


def fit_line_gd(x, y, learning_rate=0.01, epochs=5000):
    slope = 0.0
    intercept = 0.0
    for _ in range(epochs):
        d_slope, d_intercept = mse_gradient(x, y, slope, intercept)
        slope -= learning_rate * d_slope
        intercept -= learning_rate * d_intercept
    return slope, intercept


def predict_line(slope, intercept, x):
    return [slope * xi + intercept for xi in x]
