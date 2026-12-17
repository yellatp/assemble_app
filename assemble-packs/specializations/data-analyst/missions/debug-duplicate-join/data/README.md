# Synthetic revenue dataset

Deterministic synthetic data for the `debug-duplicate-join` mission. No real orders,
customers or revenue are present.

- `orders.sql` — 120 orders, columns `order_id`, `customer_id`, `region`, `amount`.
- `attributions.sql` — 2 attribution rows per order (`email` + `social`).
- `generate.mjs` — regenerates the SQL seeds and `evidence/joined_sample.csv`. Run
  `node generate.mjs`.

Generation rule (fixed seed `20260101`, mulberry32 PRNG):

- `order_id` = `O-0001` … `O-0120`.
- `customer_id` = one of 40 synthetic customers.
- `region` = one of `north`, `south`, `east`, `west`.
- `amount` = a value in `10.00 … 500.00`.

The planted flaw: each order has exactly two attribution rows, so joining `orders` to
`attributions` and summing `amount` counts every order twice.
