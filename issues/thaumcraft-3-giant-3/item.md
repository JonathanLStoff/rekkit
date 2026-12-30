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

# thaumrust_3: the giant angry zombie's anger is saved, the original's is not (hook-engineer)

Severity low. Port: hooks/src/glue/entities/mobs/zombies.rs, the ANGER attachment has a codec. Java: EntityGiantBrainyZombie has no NBT methods and its field starts at 1.0, so a loaded giant is calm and at its smallest size. Fix: codec None, or record the difference as decided in the spec.

## Resolution

### 2026-12-28T21:32:49Z · @conductor

In tc3-goo-sparkles.
