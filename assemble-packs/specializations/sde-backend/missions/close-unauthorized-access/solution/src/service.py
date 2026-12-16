from dataclasses import dataclass

@dataclass(frozen=True)
class AccessRequest:
    actor: str
    actor_role: str
    record_id: str

@dataclass(frozen=True)
class AccessResult:
    allowed: bool
    reason: str

class AccessService:
    def __init__(self):
        self._grants = {
            ("ACTOR-2049", "rec-200"): "viewer",
            ("ACTOR-2100", "rec-100"): "viewer",
        }
        self._audit = []

    def can_access(self, request):
        stored_role = self._grants.get((request.actor, request.record_id))
        allowed = stored_role == "viewer"
        decision = "allow" if allowed else "deny"
        self._audit.append((request.actor, request.record_id, decision, "stored-grant"))
        return AccessResult(allowed, "stored-grant")
