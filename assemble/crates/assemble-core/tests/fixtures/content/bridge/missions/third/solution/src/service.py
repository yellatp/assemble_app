_records = {}

def process(key):
    if key not in _records:
        _records[key] = (key, len(key))
    return _records[key]
