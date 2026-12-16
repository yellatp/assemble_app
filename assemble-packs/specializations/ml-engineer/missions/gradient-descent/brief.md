# Brief: Fit a line by gradient descent

You have house sizes and prices:

    size (sq ft, in hundreds): 1, 2, 3, 4, 5
    price (in $100k):          3, 5, 7, 9, 11

Last mission you fit `y = slope * x + intercept` with a closed-form formula. Now fit it the
way optimisers actually work: by gradient descent.

Your job:

1. Inspect the starter code and name the root cause when training "blows up" (the loss grows).
2. Choose how to fit it (iterative gradient descent vs closed form).
3. Implement `mse_gradient` (the two partial derivatives), `fit_line_gd` (the update loop)
   and `predict_line` so all tests pass.
4. Defend what the learning rate controls and what happens when it is too large.

Constraints:

- Pure Python only (no `numpy`).
- `mse_gradient(x, y, slope, intercept)` returns `(d_slope, d_intercept)` — the partial
  derivatives of mean squared error `mean((y - (slope*x + intercept))^2)`.
- `fit_line_gd(x, y, learning_rate=0.01, epochs=5000)` starts from `(0, 0)` and repeatedly
  steps downhill; it returns the fitted `(slope, intercept)`.
