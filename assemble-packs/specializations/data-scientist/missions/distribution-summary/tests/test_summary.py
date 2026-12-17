def run():
    count, mean, variance = service.summarize([1, 2, 3, 4, 5])
    assert count == 5, f"expected count 5, got {count}"
    assert abs(mean - 3.0) < 1e-9, f"expected mean 3.0, got {mean}"
    assert abs(variance - 2.0) < 1e-9, f"expected variance 2.0, got {variance}"
    count, mean, variance = service.summarize([])
    assert (count, mean, variance) == (0, 0.0, 0.0), f"expected (0, 0.0, 0.0) for empty input, got {(count, mean, variance)}"
    return "distribution summary is correct"
