# Reference answer

The join to `attributions` duplicates each order (two attribution rows per order), so
`SUM(amount)` counts every order twice. The true revenue is `COUNT(*)` and `SUM(amount)` over
the `orders` table alone: 120 orders and 30287.14.
