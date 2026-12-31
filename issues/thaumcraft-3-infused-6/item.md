---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: infused stone xp, aura ticks and hit sparkles in glue/blocks/infused_stone.rs

mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs was still the empty stub when I read it. The block data cannot give the 3 to 7 xp (more with fortune), the random tick that trades vis with nodes, or the sparkles; the L3 xp and all L4 scenarios need it. Drop this if the coder's infused stone ticket already covers it.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-wire-3.
