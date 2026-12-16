# Brief: Fit a line to house data

You have house sizes and prices:

    size (sq ft, in hundreds): 1, 2, 3, 4, 5
    price (in $100k):          3, 5, 7, 9, 11

Model price as a line: `y = slope * x + intercept`.

Your job:

1. Inspect the starter code and name the root cause: the relationship is linear, so a
   straight line is the right model.
2. Choose how to fit it (least squares vs absolute errors).
3. Implement `fit_line` (least squares) and `predict_line` so all tests pass.
4. Defend what the slope and intercept mean, and how an outlier would pull the line.

Constraints:

- Pure Python only (no `numpy`).
- `fit_line(x, y)` returns `(slope, intercept)` minimizing the sum of squared vertical errors.
- `predict_line(slope, intercept, x)` returns the predicted y for each x.
