def run():
    precision, recall, f1 = service.evaluate(0.9)
    assert abs(precision - 1.0) < 1e-9, f"expected precision 1.0 at 0.9, got {precision}"
    assert abs(recall - 0.25) < 1e-9, f"expected recall 0.25 at 0.9, got {recall}"
    assert abs(f1 - 0.4) < 1e-9, f"expected f1 0.4 at 0.9, got {f1}"
    _, recall, _ = service.evaluate(0.5)
    assert abs(recall - 1.0) < 1e-9, f"expected recall 1.0 at 0.5, got {recall}"
    return "threshold evaluation is correct"
