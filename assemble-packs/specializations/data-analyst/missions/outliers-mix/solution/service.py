"""Reference solution (withheld from learners)."""
import assemble_data


def _median(values):
    n = len(values)
    return values[n // 2] if n % 2 == 1 else (values[n // 2 - 1] + values[n // 2]) / 2


def month_stats(month):
    connection = assemble_data.connection()
    count, mean, low, high = connection.execute(
        "SELECT COUNT(*), AVG(amount), MIN(amount), MAX(amount) FROM orders WHERE month = ?",
        (month,),
    ).fetchone()
    values = [
        row[0]
        for row in connection.execute(
            "SELECT amount FROM orders WHERE month = ? ORDER BY amount", (month,)
        )
    ]
    return count, float(mean), _median(values), float(high - low)
