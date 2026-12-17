# Hints

## Hint 1
Compute the median for each month — does it move as much as the mean?

## Hint 2
`SELECT segment, COUNT(*), AVG(amount) FROM orders WHERE month='curr' GROUP BY segment` shows the mix shift.

## Hint 3
The median is the middle value of the sorted amounts; the range is `MAX(amount) - MIN(amount)`.
