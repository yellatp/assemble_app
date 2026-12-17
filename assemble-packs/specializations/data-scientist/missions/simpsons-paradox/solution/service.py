"""Reference solution (withheld from learners)."""
import assemble_data


def admission_summary():
    rows = assemble_data.rows("admissions")

    def rate(dept, gender):
        group = [r for r in rows if r["department"] == dept and r["gender"] == gender]
        return sum(int(r["admitted"]) for r in group) / len(group)

    def overall(gender):
        group = [r for r in rows if r["gender"] == gender]
        return sum(int(r["admitted"]) for r in group) / len(group)

    return (
        overall("male"),
        overall("female"),
        rate("A", "male"),
        rate("A", "female"),
        rate("B", "male"),
        rate("B", "female"),
    )
