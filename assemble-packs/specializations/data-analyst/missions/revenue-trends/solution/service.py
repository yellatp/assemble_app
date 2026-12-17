"""Reference solution (withheld from learners)."""
import assemble_data


def summarize():
    connection = assemble_data.connection()
    count, mean = connection.execute(
        "SELECT COUNT(*), AVG(processing_days) FROM claims"
    ).fetchone()
    values = [
        row[0]
        for row in connection.execute(
            "SELECT processing_days FROM claims ORDER BY processing_days"
        )
    ]
    n = len(values)
    median = values[n // 2] if n % 2 == 1 else (values[n // 2 - 1] + values[n // 2]) / 2
    return count, float(mean), median
