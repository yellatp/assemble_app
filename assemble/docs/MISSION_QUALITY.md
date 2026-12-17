# Mission quality standard

A mission may ship only if a learner can solve it by reasoning from what they are shown.
This document is the standard; `pack-cli validate` enforces the parts that can be checked
mechanically, and a human review covers the rest. Every violation blocks the pack from
passing validation or review.

## 1. Evidence leads to the root cause

- The `evidence` files must, together with the brief, contain enough to identify the root
  cause. A learner who reads them can name the cause without guessing.
- **An unwritten stub is not evidence.** A file whose body is `raise NotImplementedError`
  (or a bare `pass`) teaches nothing. `accepted_citations` must never point at such a file.
- *Automated*: citations must not reference a file that contains `raise NotImplementedError`.
- *Reviewed*: whether the evidence is genuinely sufficient is a human judgment, not a check.

## 2. Wrong answers are plausible and explained

- Every wrong root cause and every non-best decision option must be a mistake a real
  practitioner could make — not a nonsense placeholder.
- Each wrong root cause and each non-best decision option carries `why_wrong`: one line
  explaining why it is wrong, shown only **after** the learner answers.
- *Automated*: every `correct: false` root cause and every decision option with fewer points
  than the best option must have a non-empty `why_wrong`.
- *Reviewed*: whether the mistake is genuinely plausible.

## 3. Tests check behaviour, not internals

- Tests call the public behaviour (the functions the brief promises) and assert on the
  returned values. They never reach into private attributes such as `_writes`, `_audit` or
  `_last_scan_count`.
- *Automated*: test files of an offered role must not access `._` attributes.

## 4. Edge cases; a hard-coded answer fails

- Tests include edge cases (empty input, single item, ties, extremes) so a solution that
  returns a fixed answer cannot pass.
- *Automated*: each offered-role mission must carry at least two `assert` statements across
  its test files.
- *Reviewed*: whether the cases are the *right* edge cases.

## 5. Starter fails, solution passes

- The starter (learner's starting point) must fail the critical tests; the reference solution
  must pass every test. This is the primary correctness gate.
- *Automated*: `pack-cli verify` runs both and fails if the starter passes a critical test or
  the solution fails any test.

## 6. Hints come in three levels, one at a time

- `hints.md` has exactly three levels, headed `## Hint 1`, `## Hint 2`, `## Hint 3`, from
  least to most revealing.
- The app reveals them one at a time: each request for a hint returns the next unseen level.
- *Automated*: `hints.md` must contain exactly the three sections; `request_hint` returns the
  level at index `hints_used`.

## 7. Briefs state the business question, the audience and the constraints

- Every brief names the business question being answered, the audience who will act on the
  result, and the constraints (data, rules, time, or what must not be done).
- *Reviewed*: this is read by a human; there is no reliable mechanical check for it.
