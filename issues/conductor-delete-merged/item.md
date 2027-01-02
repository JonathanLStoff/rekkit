---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# conductor: delete the merged entry sleep_bag_continue_sleep in planning/mods/openblocks.features.json (about line 2914); it was created by a check run after I renamed the id, and the part file keeps sleep_bag_isinbed_patch

make fleet-tickets CHECK=1 reports 'no ticket covers feature sleep_bag_continue_sleep'; the merged outline is not owned by this bead

## Resolution

### 2026-12-30T22:03:41Z · @conductor

The entry sleep_bag_continue_sleep is no longer in planning/mods/openblocks.features.json.
