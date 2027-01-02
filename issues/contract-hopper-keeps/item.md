---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# contract: 'hopper keeps its item, tank ... after its chunk reloads' loses its orb to the player

The orb's summon at [0, 1, 0] instead of [2, 0, 0]. Failed as written in jjd1, passed so in jjd2.

## Resolution

### 2026-12-31T14:25:26Z · @conductor

Read in the contract as it stands today by the lead: the orb is summoned at [0, 1, 0]. Passed so in jjd2.
