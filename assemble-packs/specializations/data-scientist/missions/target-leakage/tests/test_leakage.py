def run():
    leak = service.holdout_accuracy("engagement_score")
    assert abs(leak - 1.0) < 1e-9, f"expected engagement_score accuracy 1.0, got {leak}"
    age = service.holdout_accuracy("age")
    assert age < 1.0, f"expected age accuracy below 1.0, got {age}"
    return "leakage detected"
