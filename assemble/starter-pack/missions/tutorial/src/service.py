from dataclasses import dataclass

@dataclass(frozen=True)
class TransferRequest:
    key: str
    amount: str
    account: str

@dataclass(frozen=True)
class TransferResult:
    transfer_id: str
    status: str

class TransferService:
    def __init__(self):
        self._writes = []
        self._next_id = 1

    def process(self, requests):
        results = []
        for request in requests:
            transfer = TransferResult(f"txn-{self._next_id}", "committed")
            self._next_id += 1
            self._writes.append((request.key, transfer))
            results.append(transfer)
        return results
