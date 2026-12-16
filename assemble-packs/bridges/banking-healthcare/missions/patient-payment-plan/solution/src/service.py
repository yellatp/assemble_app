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
        self._plans = {}
        self._consents = {"claim-410": True}

    def coordinate(self, requests):
        results = []
        for request in requests:
            existing = self._plans.get(request.plan_key)
            if existing is not None:
                results.append(existing)
                continue
            if not self._consents.get(request.claim_id, False):
                results.append(PaymentPlanResult("consent-missing", False, False))
                continue
            result = PaymentPlanResult("scheduled", True, True)
            self._plans[request.plan_key] = result
            results.append(result)
        return results
