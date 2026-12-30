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

# thaumrust_3: take the eight crystals out of the crystal capacitor's world model

The renderer draws the eight cubes, bobbing and tinted, so the resting ones in the block model show as well, untinted. Make a second model without the eight elements named "crystal" (shell and inside_* stay) and point blockstates/crystal_capacitor.json to it. The item keeps models/block/crystal_capacitor.json with its tint for 50 vis.

## Resolution

### 2026-12-28T06:50:48Z · @conductor

In the text of the ticket that does it.
