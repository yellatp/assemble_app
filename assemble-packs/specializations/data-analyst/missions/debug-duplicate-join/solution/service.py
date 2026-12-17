"""Reference solution (withheld from learners)."""
import assemble_data


def summarize_revenue():
    connection = assemble_data.connection()
    count, total = connection.execute(
        "SELECT COUNT(*), SUM(amount) FROM orders"
    ).fetchone()
    return count, float(total)
