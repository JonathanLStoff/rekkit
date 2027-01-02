---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 candles: outline and test no collision, hardness, wick, drips and particles for all 16 colours

BlockCandle.e returns null (no collision), hardness is 0.1, display ticks give smoke and flame at y+0.7, and BlockCandleRenderer draws 1-5 drips and an uncoloured wick (sprite 66). The outline has no attribute for any of these and contract B has no scenario, so a port without them would pass contract B.
