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

# thaumrust_3: water does not wash away tallow candles and nitor

Medium. Owner: content-author. Java BlockCandle:13 and BlockNitor:12 use material agi.q (circuits), which flowing water and lava displace, dropping the item. The engine lets fluid displace only blocks in #minecraft:washed_away_by_fluids (horizon-world level/fluids.rs:478-479), and content/data/minecraft/tags/block has no such file, so water stops at them. Fix: add washed_away_by_fluids.json with the 16 candles and nitor (mods/buildrust has one as a model). Check at the same time whether the mod's flowers and saplings need it; they were not reviewed here.

## Resolution

### 2026-12-28T21:57:38Z · @conductor

In tc3-washed-away / tc3-bore-dust.
