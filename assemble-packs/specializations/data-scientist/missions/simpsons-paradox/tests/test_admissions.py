def run():
    male, female, a_male, a_female, b_male, b_female = service.admission_summary()
    assert abs(male - 0.5667) < 1e-3, f"expected overall male ~0.5667, got {male}"
    assert abs(female - 0.4833) < 1e-3, f"expected overall female ~0.4833, got {female}"
    assert abs(a_male - 0.70) < 1e-9, f"expected A male 0.70, got {a_male}"
    assert abs(a_female - 0.75) < 1e-9, f"expected A female 0.75, got {a_female}"
    assert abs(b_male - 0.30) < 1e-9, f"expected B male 0.30, got {b_male}"
    assert abs(b_female - 0.35) < 1e-9, f"expected B female 0.35, got {b_female}"
    assert male > female, f"expected overall male > female, got {male} vs {female}"
    assert a_female > a_male and b_female > b_male, "expected women favoured within each department"
    return "Simpson's paradox is correct"
