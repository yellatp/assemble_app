"""Reference solution (withheld from learners)."""
import assemble_data


def experiment_summary():
    rows = assemble_data.rows("experiment")

    def rate(group):
        group_rows = [row for row in rows if row["group"] == group]
        return sum(int(row["converted"]) for row in group_rows) / len(group_rows)

    control = rate("control")
    treated = rate("treated")
    return control, treated, treated - control
