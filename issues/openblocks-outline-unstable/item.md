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

# openblocks outline: the Unstable (explosive) blast does not hurt its wearer

The outline's hazard line says nothing excludes the wearer. ExplosiveEnchantmentsHandler line 49 passes the wearer as the explosion's source entity, and vanilla's explosion skips its source entity. The vanilla part is from knowledge of the game, its class is not in the decompiled folder; confirm it before editing the outline.

## Resolution

### 2026-12-30T02:35:08Z · @conductor

Corrected in the group's page (ExplosiveEnchantmentsHandler.java 49).
