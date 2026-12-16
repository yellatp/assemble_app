# Hints

## Hint 1

MSE is `L = mean((y_i - (m*x_i + b))^2)`. Its partial derivatives are
`dL/dm = mean(-2 * x_i * (y_i - (m*x_i + b)))` and
`dL/db = mean(-2 * (y_i - (m*x_i + b)))`.

## Hint 2

Start `m = 0`, `b = 0`, then loop `epochs` times: `m -= learning_rate * dL/dm`,
`b -= learning_rate * dL/db`.

## Hint 3

`predict_line` is just `slope * x_i + intercept` for each `x_i`. If the loss grows every
epoch, the learning rate is too large — the steps overshoot the minimum.
