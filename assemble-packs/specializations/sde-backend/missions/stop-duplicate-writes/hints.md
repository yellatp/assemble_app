# Hints

## Hint 1

Compare the key on the two request log entries. Ask yourself what the service does with that key before it writes a {{entity.write}}.

## Hint 2

Look at the line in `service.py` where a new {{entity.write}} is created for every loop iteration. What state would stop the second iteration from writing?

## Hint 3

A time window only narrows the bug. Store a stable key with the committed result and reject a reused key whose payload changed.
