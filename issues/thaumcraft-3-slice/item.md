---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: slice the six crucible textures from ss_core.png

The crucible models name textures that do not exist, and asset-map.json has no slices. Needed in textures/block, from thaumcraft/resources/ss_core.png (16 px tiles, keep the transparency): crucible_top #9, crucible_bottom #10, crucible_side #11, crucible_item_top #12, crucible_inner #13, crucible_inner_bottom #14. Until then the crucible shows missing textures. Owner: asset role.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-tex-missing.
