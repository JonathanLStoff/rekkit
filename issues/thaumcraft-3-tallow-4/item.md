---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: tallow candle contracts do not test the wick sprite, drips, particles, tint or missing collision

BlockCandleRenderer:26-56 draws an uncoloured wick with ss_core.png 66 and 1-5 drips, BlockCandle:74 returns no collision box and :90-96 spawns smoke and flame. None is an outlined attribute, so a port without them would pass.
