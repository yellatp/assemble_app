"""Reference solution (withheld from learners)."""
import assemble_data


def conversion_summary():
    connection = assemble_data.connection()
    total, conversions = connection.execute(
        "SELECT COUNT(*), SUM(COALESCE(converted, 0)) FROM sessions"
    ).fetchone()
    return total, conversions, conversions / total
