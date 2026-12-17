# Hints

## Hint 1
Read `evidence/revenue_query.sql`. Count how many rows in `attributions` belong to a single order.

## Hint 2
`SELECT order_id, COUNT(*) FROM attributions GROUP BY order_id` shows that every order appears twice.

## Hint 3
Sum directly from the `orders` table — or de-duplicate the order ids before summing.
