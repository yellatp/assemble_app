# Hints

## Hint 1
Compute the conversion rate for each group: `SUM(converted) / COUNT(*)` per `grp`.

## Hint 2
`SELECT grp, COUNT(*), SUM(converted) FROM campaign GROUP BY grp` gives both groups.

## Hint 3
The lift is `treated_rate - control_rate`; ask whether a 0.10 gap on 30-per-group is reliable.
