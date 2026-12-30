---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec for the alembic lacks its placement rule and turning

BlockCrucibleItem:25-91 places it only next to a crucible (never by clicking a crucible's top or bottom) and stores the side away from the crucible, which turns the model (TileAlembicRenderer:22-33). The spec section does not say it, and the harness's placement by a player on bare ground would fail for a correct port.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
