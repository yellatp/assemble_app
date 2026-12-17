# Hints

## Hint 1
Churn rate is the share of subscriptions that are `cancelled`: cancelled / total.

## Hint 2
`SELECT COUNT(*), SUM(CASE WHEN status = 'cancelled' THEN 1 ELSE 0 END) FROM subscriptions` gives both counts.

## Hint 3
A line chart over months with a 0%-100% (or 0%-to-max) axis shows the trend without exaggerating it.
