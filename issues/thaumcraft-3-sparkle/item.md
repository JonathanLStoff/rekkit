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

# thaumrust_3: the sparkle message has no count, so every caller shows 5 sparkles

Message::Sparkle (src/net.rs) carries only place and colour, and net_effects.rs draws SPARKLES = 5. The original gives a count: ItemElementalHoe:49,65,70 use 2 and :75 uses 3, ItemElementalShovel:60,66 use 4. Add a count to the message and to net_effects::block_sparkle, then pass 2 and 3 from Growth (tends in glue/items/tools.rs) and 4 from the shovel (lay). Both files belong to other tickets.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
