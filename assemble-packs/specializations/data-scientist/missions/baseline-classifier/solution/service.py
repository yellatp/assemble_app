"""Reference solution (withheld from learners)."""
import assemble_data


def baseline_report():
    rows = assemble_data.rows("loans")
    split = int(len(rows) * 0.7)
    test = rows[split:]
    tp = fn = fp = tn = 0
    for row in test:
        actual = int(row["defaulted"])
        predicted = 0  # majority baseline: always "no default"
        if predicted == 1 and actual == 1:
            tp += 1
        elif predicted == 1 and actual == 0:
            fp += 1
        elif predicted == 0 and actual == 0:
            tn += 1
        else:
            fn += 1
    accuracy = (tp + tn) / len(test)
    recall = tp / (tp + fn) if (tp + fn) else 0.0
    precision = tp / (tp + fp) if (tp + fp) else 0.0
    f1 = 2 * precision * recall / (precision + recall) if (precision + recall) else 0.0
    return accuracy, recall, f1
