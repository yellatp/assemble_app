# Hints

## Hint 1

For squared error, write `L(b) = sum((y - b)^2)`, differentiate with respect to `b`, set the
derivative to zero, and solve. What is `b`?

## Hint 2

For absolute error, sort the values. For an odd-length list the median is the middle element;
for an even-length list it is the average of the two middle elements.

## Hint 3

Gradient descent on mean squared error: the gradient at `b` is `(2 / n) * sum(b - y_i)`.
Update `b = b - lr * gradient` for the given number of steps.
