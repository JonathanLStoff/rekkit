---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: textures/particle/vortex.png looks like an unused duplicate of block/vortex.png

aura_render.rs and render_arcane_bore.rs both sample block/vortex; asset-map.json has the same source sheet under particle/ too. Not in this ticket, so left in place.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Checked or fixed by tc3-last-small.
