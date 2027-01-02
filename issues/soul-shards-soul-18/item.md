---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: soul_crystal.json uses block properties check-mods does not know (occludes, render_shape)

It fails make check-mods for the whole mod, which blocks confirming soul-shards-soul-10. The spec's block properties table names both for the crystal, and occludes for the soul cage, so the cage will probably fail the same way. Whether they belong elsewhere in the JSON or the checker or engine lacks them was not looked into.

## Resolution

### 2026-12-28T17:54:09Z · @conductor

Fixed in commit 91f9fe86: check-mods knows the engine's block properties; it passes on this mod.
