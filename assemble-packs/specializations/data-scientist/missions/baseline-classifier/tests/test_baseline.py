def run():
    accuracy, recall, f1 = service.baseline_report()
    assert abs(accuracy - 0.90) < 1e-9, f"expected accuracy 0.90, got {accuracy}"
    assert recall == 0.0, f"expected recall 0.0, got {recall}"
    assert f1 == 0.0, f"expected f1 0.0, got {f1}"
    return "baseline report is correct"
