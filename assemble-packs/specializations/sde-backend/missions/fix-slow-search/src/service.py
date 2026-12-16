from dataclasses import dataclass

@dataclass(frozen=True)
class Record:
    reference: str
    title: str

class SearchService:
    def __init__(self, records):
        self._records = list(records)
        self._last_scan_count = 0

    def put(self, record):
        self._records.append(record)

    def search(self, term):
        normalized = term.strip().lower()
        self._last_scan_count = len(self._records)
        return [
            record
            for record in self._records
            if normalized in record.reference.lower() or normalized in record.title.lower()
        ]
