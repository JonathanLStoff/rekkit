---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: confirm the alpha test's 0.1 limit and look at the aura nodes in the game

node.wgsl drops texels of alpha <= 0.1. The limit is vanilla 1.4.7's default from memory; its source is not in assets/. 12 to 28 percent of the texels of six node sheets have alpha 1 to 25 of 255 (aura_lock 0.4 percent), so a wrong limit is visible. The new shader has not been drawn in the game yet.

## Resolution

### 2026-12-29T07:04:35Z · @conductor

Seen in game: normal, pure, dark and unstable nodes draw right; 0.1 is the game's own alpha limit.
