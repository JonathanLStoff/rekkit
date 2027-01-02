---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# horizon: does a mod have a way to add a piece to the village template pools?

sg-tower-village needs it; replacing the vanilla pool files would clash with other mods.

## Resolution

### 2026-12-27T22:43:58Z · @conductor

Exists: Lithostitched's add_template_pool_elements modifier (horizon/docs/modding/src/how-to/content-mods.md:1328) adds to a pool without replacing the vanilla file. sg-tower-village uses it.
