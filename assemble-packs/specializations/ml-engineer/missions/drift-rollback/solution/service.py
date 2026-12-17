"""Reference solution (withheld from learners)."""
import assemble_data


def drift_summary():
    rows = assemble_data.rows("monitoring")
    first = float(rows[0]["accuracy"])
    last = rows[-1]
    return float(last["accuracy"]), float(last["drift_score"]), first - float(last["accuracy"])
