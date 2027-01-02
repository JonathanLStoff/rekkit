---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the falling flux goo is drawn with sprite #15 instead of #14

Severity medium. Owner: hook-engineer (renderer), asset-smith (texture). Port: mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs, const MODEL = thaumrust_3:block/flux_goo, used by Square::submit; that model's faces are all block/flux_goo_all, the goo block's sprite, ss_world #15. Java: EntityFallingFluxGooRenderer:17 has int i = 14 on /thaumcraft/resources/ss_world.png; only BlockFluxGoo#a(int) returns 15. Fix: slice ss_world #14 to its own texture and draw the square with it; size 0.8 and alpha 0.8 are right already. I did not open the two sprites to see how much they differ. The original never registers this renderer, so the spec's choice to draw the entity stands; only the sprite is wrong.

## Resolution

### 2026-12-28T21:32:49Z · @conductor

In tc3-goo-sparkles.
