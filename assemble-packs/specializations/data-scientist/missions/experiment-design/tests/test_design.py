def run():
    control, lift, n = service.design_summary()
    assert abs(control - 0.50) < 1e-9, f"expected control 0.50, got {control}"
    assert abs(lift - 0.10) < 1e-9, f"expected lift 0.10, got {lift}"
    assert abs(n - 392) < 1, f"expected sample size ~392, got {n}"
    return "experiment design is correct"
