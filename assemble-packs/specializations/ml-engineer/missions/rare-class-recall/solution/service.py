"""Reference solution (withheld from learners)."""
import assemble_data


def evaluate(threshold):
    rows = assemble_data.rows("transactions")
    tp = fp = tn = fn = 0
    for row in rows:
        actual = int(row["fraud"])
        predicted = 1 if float(row["score"]) >= threshold else 0
        if predicted == 1 and actual == 1:
            tp += 1
        elif predicted == 1 and actual == 0:
            fp += 1
        elif predicted == 0 and actual == 0:
            tn += 1
        else:
            fn += 1
    precision = tp / (tp + fp) if (tp + fp) else 0.0
    recall = tp / (tp + fn) if (tp + fn) else 0.0
    f1 = 2 * precision * recall / (precision + recall) if (precision + recall) else 0.0
    return precision, recall, f1
