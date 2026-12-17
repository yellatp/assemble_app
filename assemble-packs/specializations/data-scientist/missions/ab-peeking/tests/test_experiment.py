def run():
    control, treated, lift = service.experiment_summary()
    assert abs(control - 0.50) < 1e-9, f"expected control 0.50, got {control}"
    assert abs(treated - 0.51) < 1e-9, f"expected treated 0.51, got {treated}"
    assert abs(lift - 0.01) < 1e-9, f"expected lift 0.01, got {lift}"
    return "experiment summary is correct"
