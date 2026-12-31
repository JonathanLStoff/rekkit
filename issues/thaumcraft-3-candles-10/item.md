---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 candles: check body colour, wick and drips by photo

BlockCandle#g_ tints ss_core.png#67 with BlockMarkerItem.colors[meta], and BlockCandleRenderer:26-56 draws 1-5 drips and an uncoloured wick (#66). The documented contract fields hold only the sprite, so six candles all drawn white might pass.
