from dataclasses import dataclass

@dataclass(frozen=True)
class PaymentPlanRequest:
    plan_key: str
    claim_id: str
    amount: str
    consent_ok: bool

@dataclass(frozen=True)
class PaymentPlanResult:
    status: str
    claim_committed: bool
    transfer_scheduled: bool

class PaymentPlanService:
    def __init__(self):
        self._plans = []

    def coordinate(self, requests):
        results = []
        for request in requests:
            if request.consent_ok:
                result = PaymentPlanResult("scheduled", True, True)
            else:
                result = PaymentPlanResult("consent-missing", False, False)
            self._plans.append((request.plan_key, result))
            results.append(result)
        return results
