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

# fan: outline level for the velocity cap is L5 but the cap is a push-size guard (L4)

planning/mods/openblocks.features.json lists 'L5: a velocity cap on the push is added by the port'; the push is an interaction (TileEntityFan#func_145845_h lines 53-61 and the spec's cone rule), so the attribute should be L4. The scenario was written at level 5 only because the attribute says L5; change the level to 4 if the cap is part of the push.

## Resolution

### 2026-12-30T00:55:49Z · @conductor

The attribute was wrong altogether: the original has no cap. Removed from the features file; decision 18 in openblocks.groups.md.
