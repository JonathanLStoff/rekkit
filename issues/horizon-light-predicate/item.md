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

# horizon: the light predicate ignores the night

`execute if predicate {type:"minecraft:location_check",predicate:{light:{light:N}}}` answers 15 under the open sky at midnight. Vanilla's LightPredicate takes getMaxLocalRawBrightness(pos), which subtracts the sky's darkening (11 at midnight, so 4). Seen with `time set midnight` and `time set 18000`, 10 ticks later. In a dark box the value is right. thaumrust_3's tests now read the block light with `horizon-ctl light`.
