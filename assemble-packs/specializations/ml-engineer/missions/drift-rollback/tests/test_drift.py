def run():
    accuracy, drift, drop = service.drift_summary()
    assert abs(accuracy - 0.82) < 1e-9, f"expected accuracy 0.82, got {accuracy}"
    assert abs(drift - 0.65) < 1e-9, f"expected drift 0.65, got {drift}"
    assert abs(drop - 0.13) < 1e-9, f"expected drop 0.13, got {drop}"
    return "drift summary is correct"
