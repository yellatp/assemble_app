def run():
    prev = service.month_stats("prev")
    curr = service.month_stats("curr")
    assert prev[0] == 200, f"expected 200 prev orders, got {prev[0]}"
    assert abs(prev[1] - 50) < 3, f"expected prev mean ~50, got {prev[1]}"
    assert abs(prev[2] - 50) < 3, f"expected prev median ~50, got {prev[2]}"
    assert prev[3] < 30, f"expected prev range < 30, got {prev[3]}"
    assert curr[0] == 205, f"expected 205 curr orders, got {curr[0]}"
    assert curr[1] > 150, f"expected curr mean inflated > 150, got {curr[1]}"
    assert abs(curr[2] - 53) < 5, f"expected curr median ~53, got {curr[2]}"
    assert curr[3] > 3000, f"expected curr range > 3000, got {curr[3]}"
    return "month comparison is correct"
