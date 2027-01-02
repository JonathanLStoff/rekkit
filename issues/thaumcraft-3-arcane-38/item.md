---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane ear has no cups: extract ss_core.png#45 and #61, then add the 8 boxes

BlockWoodenDeviceRenderer:83-107 draws four two-part cups round the post with cl 44: sprite 61 on top and bottom, 45 on the sides (BlockWoodenDevice#a:63-70). Neither sprite is in asset-map.json, so the model leaves the cups out.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
