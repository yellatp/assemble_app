# Hints

## Hint 1
`assemble_data.connection()` returns an in-memory SQLite connection seeded with the `claims`
table.

## Hint 2
`SELECT COUNT(*), AVG(processing_days) FROM claims` gives the count and mean.

## Hint 3
Fetch `processing_days` ordered ascending, then return `(count, mean, median)` — average the two
middle values for an even number of rows.
