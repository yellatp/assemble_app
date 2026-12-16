def run():
    service_module = service
    instance = service_module.PaymentPlanService()
    request = service_module.PaymentPlanRequest("plan-412", "claim-410", "120.00", True)
    result = instance.coordinate([request])[0]
    assert result.status == "scheduled"
    assert result.claim_committed is True
    assert result.transfer_scheduled is True
    return "valid plan schedules both domains"
