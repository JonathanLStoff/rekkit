---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check which sprite the original's falling flux goo uses (#14 or #15)

Ticket thaumcraft-3-texture-2 says the original uses ss_world.png#14 for goo; the block uses #15 and flux_goo_all is now that. hooks/src/glue/entities/falling_goo.rs draws the falling goo with the block's model, so if the original entity renderer does use #14, it needs its own model and texture.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-aura.
