-- Revenue report: sums order amount after joining to attribution channels.
SELECT SUM(o.amount) AS revenue
FROM orders o
JOIN attributions a ON a.order_id = o.order_id;
