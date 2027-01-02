---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract sleeping_bag: armour points must be read at night

By day the original takes a worn bag off in the next tick, so the scenario reads 0. The corrected one plays at night; what it expects (6) is unchanged, and it passes. The budget stopped me before I could put the JSON here. Paste: the entry 'bag is iron chest armour of 6 points' (its "s" object) of target/fleet/scratch/openblocks-sleeping-bag-4/paste.json.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Pasted; passed in ks3.
