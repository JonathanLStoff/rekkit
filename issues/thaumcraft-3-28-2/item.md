---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: 28 block and item textures missing (infernal_furnace_*, empty_space_all, alumentum, iron_golem_guardian)

make check-mods COMPLETE=1 lists them as named by a model but absent, while contract-check OWNER=asset-smith reports nothing for them. Skip if another ticket already covers them.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-tex-missing.
