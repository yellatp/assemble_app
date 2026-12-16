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

@dataclass(frozen=True)
class StoredTransfer:
    amount: str
    account: str
    result: TransferResult

class TransferService:
    def __init__(self):
        self._writes = []
        self._keys = {}
        self._next_id = 1

    def process(self, requests):
        results = []
        for request in requests:
            stored = self._keys.get(request.key)
            if stored is not None:
                if stored.amount != request.amount or stored.account != request.account:
                    raise ValueError("idempotency key reused with a different payload")
                results.append(stored.result)
                continue
            transfer = TransferResult(f"txn-{self._next_id}", "committed")
            self._next_id += 1
            self._writes.append((request.key, transfer))
            self._keys[request.key] = StoredTransfer(request.amount, request.account, transfer)
            results.append(transfer)
        return results
