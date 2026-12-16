# Reference answer

Gradient descent minimises the mean squared error by repeatedly stepping opposite the
gradient. Starting at `(0, 0)`, the fitted line converges to `y = 2x + 1` (slope `2`,
intercept `1`), the same least-squares line as the closed form. The learning rate controls
step size: too small converges slowly; too large overshoots and the loss grows instead of
shrinking. The gradient points uphill, so subtracting `learning_rate * gradient` moves
downhill.
