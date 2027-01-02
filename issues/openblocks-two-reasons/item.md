---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
---

# openblocks: two reasons for scripts/qa/use_first.json

mods/openblocks/hooks/src/gadgets/devnull.rs: "a /dev/null whose block has no room ends the click, so the clicked chest stays shut"; mods/openblocks/hooks/src/gadgets/wrench.rs: "the wrench turns the clicked block (a paint mixer, a dispenser) that would open its screen first"

## Comments

### 2027-01-01T01:11:50Z · @lead

Both reasons are in scripts/qa/use_first.json (59ef2fac7); the contract check no longer names the two files.
