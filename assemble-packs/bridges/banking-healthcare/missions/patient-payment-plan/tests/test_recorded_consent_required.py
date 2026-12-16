def run():
    service_module = service
    instance = service_module.PaymentPlanService()
    request = service_module.PaymentPlanRequest("plan-411", "claim-999", "120.00", True)
    result = instance.coordinate([request])[0]
    assert result.status == "consent-missing"
    assert result.claim_committed is False
    assert result.transfer_scheduled is False
    return "recorded consent is required"
