---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-5-extract
closed: 2026-12-29
closed_by: conductor
---

# Animated textures need .mcmeta copies

xpjuicestill, xpjuiceflowing, manipulator_up/down/detected, height_map, sky_inactive, autoenchantmenttable_top and pedometer_moving have .mcmeta animation files in the jar; the asset tool copies only the png. The animated sprites will not animate until the tool copies the .mcmeta.

## Resolution

### 2026-12-30T00:56:09Z · @conductor

Now ticket openblocks-asset-map-2.
