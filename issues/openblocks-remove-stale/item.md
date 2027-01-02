---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks: remove stale generic and generic_unstackable from planning/mods/openblocks.features.json

The map outline still lists the old items generic and generic_unstackable; base.features.json replaces them with the eleven material ids, so make fleet-tickets CHECK reports 'no ticket covers item generic' and 'item generic_unstackable'. That file is the map writer's, not base's.

## Resolution

### 2026-12-29T23:08:00Z · @issuectl

Done.
