# Hints

## Hint 1
Compare `COUNT(*)` against `COUNT(converted)` — how many rows does the AVG ignore?

## Hint 2
`SELECT COUNT(*), COUNT(converted), SUM(COALESCE(converted,0)) FROM sessions` shows the nulls.

## Hint 3
The rate is `SUM(COALESCE(converted,0)) / COUNT(*)` — nulls count as not converted, in both parts.
