# Hints

## Hint 1
`mean = sum(values) / len(values)`.

## Hint 2
Population variance is the mean of the squared deviations from the mean:
`sum((value - mean) ** 2 for value in values) / len(values)`.

## Hint 3
Return `(count, mean, variance)`.
