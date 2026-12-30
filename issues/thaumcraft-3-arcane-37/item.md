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

# thaumrust_3: arcane_glow.png is the purple placeholder; paint the animated grey noise

asset-map.json says the original paints over ss_world.png#18 with grey noise every tick (FXAnimatedLava, ClientProxy:225). The levitator multiplies its tints into this texture, so the opaque purple gives a black top and wrong bottom and sides. It needs a grey animated texture with an .mcmeta at the same path; the model needs no change.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
