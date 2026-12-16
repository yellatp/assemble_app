from dataclasses import dataclass

@dataclass(frozen=True)
class WriteRequest:
    key: str
    amount: str
    actor: str

@dataclass(frozen=True)
class WriteResult:
    write_id: str
    status: str

@dataclass(frozen=True)
class StoredWrite:
    amount: str
    actor: str
    result: WriteResult

class WriteService:
    def __init__(self):
        self._writes = []
        self._keys = {}
        self._next_id = 1

    def process(self, requests):
        results = []
        for request in requests:
            stored = self._keys.get(request.key)
            if stored is not None:
                if stored.amount != request.amount or stored.actor != request.actor:
                    raise ValueError("idempotency key reused with a different payload")
                results.append(stored.result)
                continue
            write = WriteResult(f"txn-{self._next_id}", "committed")
            self._next_id += 1
            self._writes.append((request.key, write))
            self._keys[request.key] = StoredWrite(request.amount, request.actor, write)
            results.append(write)
        return results
