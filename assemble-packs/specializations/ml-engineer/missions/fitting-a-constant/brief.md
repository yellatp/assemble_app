# Brief: Fit one number to house prices

You have five house prices, in $100k:

    2, 3, 4, 5, 36

A simple valuation model guesses one number `b` for all of them: `y_hat = b`.

Your job:

1. Inspect the starter code and understand what each loss function measures.
2. Name the root cause: it is the *choice of loss*, not the data, that decides the answer.
3. Choose the loss (or losses) that give the most useful single number.
4. Implement `fit_squared`, `fit_absolute` and `fit_gradient` so all supplied tests pass.
5. Defend why the loss decides which average you get.

Constraints:

- Pure Python only (this sandbox has no `numpy`).
- `fit_squared(y)` must minimize `sum((y - b) ** 2)`.
- `fit_absolute(y)` must minimize `sum(abs(y - b))`.
- `fit_gradient(y, lr, steps)` must reach the same value as `fit_squared` by gradient descent,
  starting at `b = 0`.
