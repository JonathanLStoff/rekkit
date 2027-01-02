---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: run the domain crate's full unit tests and replay the contracts of the touched names

Not done after the last changes: wrench, guide, fan, target, bear_trap, bigbutton, cannon, path, flag, ladder, ropeladder, devnull, block_placer, sky, trophy, pedometer, tasty_clay, donation_station.

## Resolution

### 2026-12-31T10:17:03Z · @conductor

Done: 898 unit tests of the domain crate and 44 of the hooks pass (gate_oc2). Replayed: 53 and 194 older scenarios without a window, 259 with one; every failure was looked at, none was a fault of the code.
