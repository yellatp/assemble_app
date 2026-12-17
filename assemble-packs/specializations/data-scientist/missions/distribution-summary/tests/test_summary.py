def run():
    count, mean, variance = service.summarize([1, 2, 3, 4, 5])
    assert count == 5, f"expected count 5, got {count}"
    assert abs(mean - 3.0) < 1e-9, f"expected mean 3.0, got {mean}"
    assert abs(variance - 2.0) < 1e-9, f"expected variance 2.0, got {variance}"
    return "distribution summary is correct"
