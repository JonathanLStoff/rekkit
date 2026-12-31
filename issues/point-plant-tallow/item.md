---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# Point the plant and tallow candle models at the sliced textures, with tint and wick

models/block/{greatwood_sapling,silverwood_sapling,shimmerleaf,cinderpearl}.json name block/<name>_all, which does not exist; they should name block/<name>. The candle models I read (tallow, orange) name block/<name>_all and have one 6,0,6-10,8,10 box with no tintindex and no wick; the other candle models follow the same naming where seen. All 16 should use block/tallow_candle tinted with the contract's colour, plus the untinted block/tallow_candle_wick, 0.475-0.525 wide from 0.5 to 0.625 high (BlockCandleRenderer). Owner: content-author.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
