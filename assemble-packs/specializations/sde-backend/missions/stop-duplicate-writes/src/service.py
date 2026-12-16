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

class WriteService:
    def __init__(self):
        self._writes = []
        self._next_id = 1

    def process(self, requests):
        results = []
        for request in requests:
            write = WriteResult(f"txn-{self._next_id}", "committed")
            self._next_id += 1
            self._writes.append((request.key, write))
            results.append(write)
        return results
