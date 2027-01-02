---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun spec: spilled stacks start from the entity's middle, not the cell's corner

planning/mods/gravity_gun.md 'Block in flight entity' says each stack goes 0.1 to 0.9 into the cell; EntityBlock.java:160 adds it to this.t, this.u, this.v, the entity's position (its middle). The code follows the Java; the spec line should say so.

## Resolution

### 2026-12-28T18:21:33Z · @conductor

Spec line corrected.
