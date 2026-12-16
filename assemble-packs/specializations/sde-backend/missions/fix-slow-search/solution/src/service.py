from dataclasses import dataclass

@dataclass(frozen=True)
class Record:
    reference: str
    title: str

class SearchService:
    def __init__(self, records):
        self._records = {}
        self._last_scan_count = 0
        for record in records:
            self.put(record)

    def put(self, record):
        normalized = record.reference.strip().lower()
        self._records[normalized] = record

    def search(self, term):
        normalized = term.strip().lower()
        self._last_scan_count = 0
        record = self._records.get(normalized)
        return [record] if record is not None else []
