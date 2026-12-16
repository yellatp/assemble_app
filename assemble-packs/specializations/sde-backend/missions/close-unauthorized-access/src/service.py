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
        self._audit = []

    def can_access(self, request):
        if request.actor_role in {"viewer", "admin"}:
            self._audit.append((request.actor, request.record_id, "allow", "caller-role"))
            return AccessResult(True, "caller-role")
        self._audit.append((request.actor, request.record_id, "deny", "caller-role"))
        return AccessResult(False, "caller-role")
