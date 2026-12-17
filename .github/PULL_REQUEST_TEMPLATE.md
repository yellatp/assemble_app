## What changed

Describe the change and name the phase. For content packs, name the pack and mission.

## How it was verified

List each command and its real output. Say "not verified" for anything not run.

## Composition check (content packs only)

- [ ] Required and provided capabilities still match.
- [ ] All data is synthetic; no real customer, patient or financial records.
- [ ] No logic is duplicated from another pack or from app code.
- [ ] Line endings are LF and pack versions are updated.

## Related records

- Phase:
- FIX ID:
- ADR:

## Checklist

- [ ] The approved phase only; no later-phase work is included.
- [ ] Tests were added or updated and all tests were run (`npm test`, `cargo test`, `pack:validate`, `pack:verify`).
- [ ] No private keys, tokens or secrets.
- [ ] Commits use Conventional Commits.
