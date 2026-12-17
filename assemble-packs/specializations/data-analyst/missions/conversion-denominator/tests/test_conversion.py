def run():
    total, conversions, rate = service.conversion_summary()
    assert total == 240, f"expected 240 sessions, got {total}"
    assert conversions == 72, f"expected 72 conversions, got {conversions}"
    assert abs(rate - 0.30) < 1e-9, f"expected rate 0.30, got {rate}"
    return "conversion rate is correct"
