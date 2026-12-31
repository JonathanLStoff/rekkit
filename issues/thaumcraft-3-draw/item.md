---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: draw the Portable Hole star field and edge sparkles for empty_space

With an empty model the hole shows nothing. TileHoleRenderer draws 16 drifting layers (tunnel.png, then particlefield.png with random tints) where the hole touches solid blocks, and TileHole#surroundwithsparkles adds sparkles at the edges. This needs code or an engine renderer, not content JSON.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket be1-render-starfield (its text names this issue).
