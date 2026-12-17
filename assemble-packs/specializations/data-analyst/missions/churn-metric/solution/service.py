"""Reference solution (withheld from learners)."""
import assemble_data


def churn_summary():
    connection = assemble_data.connection()
    total, cancelled = connection.execute(
        "SELECT COUNT(*), SUM(CASE WHEN status = 'cancelled' THEN 1 ELSE 0 END) FROM subscriptions"
    ).fetchone()
    return total, cancelled, cancelled / total
