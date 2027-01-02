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

# openblocks outline: fan velocity cap labelled L5 (persistence) but it is a push bound

planning/mods/openblocks.features.json fan attribute 'L5: a velocity cap on the push is added by the port (the original has none beyond the linear decay ...)': level 5 is persistence in the level table; the push is an interaction (L4, TileEntityFan#func_145845_h, openblocks\common\tileentity\TileEntityFan.java:31-66, force at most fanForce * power/15 = 0.05 a tick). Re-label it L4, or the contract's scenario for it is level 5 and needs the same label.

## Resolution

### 2026-12-30T00:55:49Z · @conductor

Same as fan-outline-level: the cap attribute is removed; decision 18 in openblocks.groups.md.
