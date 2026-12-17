def run():
    count, mean, median = service.summarize()
    assert count == 500, f"expected 500 claims, got {count}"
    assert abs(mean - 6.22) < 1e-6, f"expected mean 6.22, got {mean}"
    assert abs(median - 5.5) < 1e-6, f"expected median 5.5, got {median}"
    return "claim summary matches the dataset"
