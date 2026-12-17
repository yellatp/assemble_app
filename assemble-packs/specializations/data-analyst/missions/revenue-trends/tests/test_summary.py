def run():
    count, mean, median = service.summarize([1, 2, 3, 4, 100])
    assert count == 5, f"expected count 5, got {count}"
    assert abs(mean - 22.0) < 1e-9, f"expected mean 22.0, got {mean}"
    assert abs(median - 3.0) < 1e-9, f"expected median 3.0, got {median}"
    return "summary statistics are correct"
