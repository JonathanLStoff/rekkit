---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: candle wick, drips, particles, hardness and no-collision have no attribute or scenario

BlockCandleRenderer:31-51 draws 1-5 drips and an uncoloured wick (sprite 66), BlockCandle:90-96 spawns smoke and flame at 0.7, BlockCandle:14 sets hardness 0.1 and BlockCandle:74-76 has no collision. The outline names none of them for the candles, so a port without them would pass.
