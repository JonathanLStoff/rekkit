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

# thaumrust_3: beam2.png is missing from textures/block

The bore's second, orange beam (FXBeamBore type 2) samples /thaumcraft/resources/beam2.png. Only beam.png and beam1.png were found under content/assets/thaumrust_3/textures. The source is assets/extracted/thaumrust_3/thaumcraft/resources/beam2.png (64x64); it belongs at textures/block/beam2.png. Without it the pipeline thaumrust_3:bore_beam_inner should not resolve: an error is logged and that beam is not drawn.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-art-2.
