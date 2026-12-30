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

# thaumrust_3: texture block/flux_goo_all is missing

models/block/flux_goo.json names thaumrust_3:block/flux_goo_all, but no file with goo in its name was in the mod's textures. The falling goo is drawn with this model; the original uses tile 14 of ss_world.png.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-tex-missing.
