---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: entity renderers cannot draw translucent (tint has no alpha)

RenderFrostShard:27,34 draws at alpha (200 - ticksInGround) / 150 with blending, so a lying shard fades out. cube and textured_quad take a 0xRRGGBB tint only; the shard sinks but does not fade.
