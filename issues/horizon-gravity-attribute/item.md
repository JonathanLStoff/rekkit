---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: low
epic: thaumcraft-3
labels:
- horizon
- mod:thaumrust_3
---

# horizon: a mob's gravity attribute is stored but ignored

A mob's `minecraft:gravity` attribute is stored but has no effect: `summon pig ~ ~ ~ {attributes:[{id:"minecraft:gravity",base:0.01d}]}` keeps base 0.01 in its data, `attribute @e[...] minecraft:gravity get` answers 0.08 and the pig falls 8 blocks in about 17 ticks. `max_health` from the same list does work. Found by a thaumrust_3 levitator test, which no longer needs it.
