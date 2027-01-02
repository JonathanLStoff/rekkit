---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: giant angry zombie's shadow is too wide

The original's shadow radius is a fixed 0.5 (ClientProxy:237). The engine multiplies the template's radius by minecraft:scale, 2.2 to 3.2. Setting shadow_radius to about 0.23 in giant_angry_zombie.json matches it when calm.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-screens.
