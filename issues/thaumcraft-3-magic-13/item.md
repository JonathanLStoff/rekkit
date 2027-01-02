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

# thaumrust_3: magic_mirror's block sheets can be the bare frame, sprite 112

contract-check wants sprite 112 on all six faces of magic_mirror, but the block sheets have the glass (113) or the linked item's picture (115) baked in. render_starfield.rs now draws glass, stars and sheen itself, so magic_mirror.png and magic_mirror_linked.png can become plain 112 for the block; first check whether the item models use the same sheets, which need the composites. After that GLASS_OUT in src/render/starfield.rs can go back to the original's recess (0.01 stars, 0.02 glass).

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
