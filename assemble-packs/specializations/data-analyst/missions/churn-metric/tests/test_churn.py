def run():
    total, cancelled, rate = service.churn_summary()
    assert total == 300, f"expected 300 subscriptions, got {total}"
    assert cancelled == 45, f"expected 45 cancellations, got {cancelled}"
    assert abs(rate - 0.15) < 1e-9, f"expected rate 0.15, got {rate}"
    return "churn rate is correct"
