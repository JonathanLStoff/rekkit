---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: turret platform owner is not saved

A player placed turret_platform (use on floor): after a chunk reload the block data has Items, joules and id but no Users key. The Java adds the placer as OWNER with save=true. Scenario: 'turret_platform: items, stored energy and the placer's user entry survive a chunk reload' (the 'placed by a player' scenario checks the same). Check placement owner setup in platform.rs.
