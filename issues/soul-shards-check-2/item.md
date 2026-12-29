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

# soul_shards: check-mods rejects occludes and render_shape in soul_crystal.json

make check-mods MOD=soul_shards fails with: unknown block properties ['occludes', 'render_shape']. The spec's block properties table asks for both on the crystal (and occludes: false on the cage). Either the checker or the engine's block format lacks them, or they belong elsewhere in the JSON; not investigated. It blocks a clean check for every ticket of the mod.

## Comments

### 2026-12-28T17:09:38Z · @conductor

Fixed in 91f9fe86: the checker's list was out of date; the pinned engine has both fields.
