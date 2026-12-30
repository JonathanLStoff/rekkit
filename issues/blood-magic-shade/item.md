---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: shade, ice_demon, boulder_fist and small_earth_golem have no body renderer

SUMMONED in glue/demon_render.rs has no row for them, so they are drawn as a vanilla husk. The box geometry is already in art/paint/entities.py MODELS.
