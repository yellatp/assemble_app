# Hints

## Hint 1

Least squares minimizes `L(m, b) = sum((y_i - (m*x_i + b))^2)`. Set the partial derivatives
with respect to `m` and `b` to zero and solve the two equations.

## Hint 2

The closed form: `slope = (n*sum(x*y) - sum(x)*sum(y)) / (n*sum(x*x) - sum(x)^2)`, then
`intercept = (sum(y) - slope*sum(x)) / n`.

## Hint 3

`predict_line` is just `slope * x_i + intercept` for each `x_i`.
