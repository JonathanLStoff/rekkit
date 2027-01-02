---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a dying fire bat falls on the wrong side

Low. Owner: hook-engineer. hooks/src/glue/entities/mobs/firebat.rs, Look::submit turns by +tipped(death_time) about z. The vanilla death turn that RenderFireBat inherits comes after a half turn about y, which the port leaves out, so the angle must be negated, as golems/render.rs does (-tipped). Worked out from the matrices, not seen in the game.

## Resolution

### 2026-12-28T21:41:47Z · @conductor

In tc3-golem-looks.
