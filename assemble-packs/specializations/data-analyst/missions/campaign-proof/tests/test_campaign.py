def run():
    control, treated, lift = service.campaign_summary()
    assert abs(control - 0.40) < 1e-9, f"expected control rate 0.40, got {control}"
    assert abs(treated - 0.50) < 1e-9, f"expected treated rate 0.50, got {treated}"
    assert abs(lift - 0.10) < 1e-9, f"expected lift 0.10, got {lift}"
    return "campaign comparison is correct"
