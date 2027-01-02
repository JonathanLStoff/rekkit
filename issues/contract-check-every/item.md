---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# contract-check: every item's level-1 'registered...' attribute reports no scenario, even with a level-1 scenario that holds and reads the item

Writer A's tasty_clay and wrench level-1 scenarios cover the attribute and act on the item (hold, give, inventory read), yet the check reports 'no scenario testing it' for level-1 placement & hitbox; the same message appears for autoanvil, beam, cartographer, canvas, crane_backpack and others. The level-1 rule for items seems to expect a placement step; the rule or the message needs fixing.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

Not a fault: for tasty_clay and wrench the check names no level-1 line; beam's scenario is in writer B's file, which this check does not read before the merge; the others had no file yet.
