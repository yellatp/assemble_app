"""Reference solution (withheld from learners)."""
import assemble_data


def campaign_summary():
    connection = assemble_data.connection()

    def rate(group):
        total, converted = connection.execute(
            "SELECT COUNT(*), SUM(converted) FROM campaign WHERE grp = ?", (group,)
        ).fetchone()
        return converted / total

    control = rate("control")
    treated = rate("treated")
    return control, treated, treated - control
