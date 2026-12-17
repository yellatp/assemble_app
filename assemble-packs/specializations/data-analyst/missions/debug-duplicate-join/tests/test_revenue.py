def run():
    count, total = service.summarize_revenue()
    assert count == 120, f"expected 120 orders, got {count}"
    assert abs(total - 30287.14) < 1e-6, f"expected 30287.14, got {total}"
    return "true revenue is correct"
