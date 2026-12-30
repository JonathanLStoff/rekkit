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

# thaumrust_3: comments on the runes shader are out of date

client/glow.rs, client/node_sparks.rs, blocks/render_crystals.rs and blocks/render_starfield.rs say the runes shader is just the sprite times the colour; it now also drops texels of alpha <= 0.1. Outside this ticket's paths. Comments only.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Checked or fixed by tc3-last-small.
