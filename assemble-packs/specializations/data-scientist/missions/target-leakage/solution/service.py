"""Reference solution (withheld from learners)."""
import assemble_data


def holdout_accuracy(feature):
    rows = assemble_data.rows("leads")
    split = int(len(rows) * 0.7)
    train, test = rows[:split], rows[split:]
    threshold = sum(float(row[feature]) for row in train) / len(train)
    correct = 0
    for row in test:
        predicted = 1 if float(row[feature]) > threshold else 0
        if predicted == int(row["converted"]):
            correct += 1
    return correct / len(test)
