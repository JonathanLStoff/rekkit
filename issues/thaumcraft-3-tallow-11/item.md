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

# thaumrust_3: tallow candles stand on the arcane bore base and the infernal furnace's walls

BlockWoodenDevice:249-252 and BlockArcaneFurnace:164-166 call their tops solid; the port's solid_top (tallow_candle.rs:45-54) refuses them as non-conductors. Low; first confirm that Forge 1.4.7's World#doesBlockHaveSolidTopSurface asks isBlockSolidOnSide.

## Resolution

### 2026-12-28T23:35:58Z · @conductor

Spec corrected, or in tc3-candle-tops.
