"""Reference solution (withheld from learners)."""
import assemble_data


def design_summary():
    rows = assemble_data.rows("pilot")

    def rate(group):
        group_rows = [row for row in rows if row["group"] == group]
        return sum(int(row["converted"]) for row in group_rows) / len(group_rows)

    control = rate("control")
    treated = rate("treated")
    lift = treated - control
    # Two proportions, two-sided 5% + 80% power (z = 1.96 + 0.84).
    z = 1.96 + 0.84
    n = 2 * (z**2) * control * (1 - control) / (lift**2)
    return control, lift, n
