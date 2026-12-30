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

# thaumrust_3: tallow candles stand on glass, ice and glowstone

Low. Owner: hook-engineer. hooks/src/glue/blocks/tallow_candle.rs:40-43 asks face_sturdy(Up, Full), which is true for these. Java BlockCandle#b:26-28 and #b_:41-43 ask World#v (solid top surface), which in 1.4.7 needs an opaque material and so refuses them. Fix: also refuse a support that is not opaque, but keep upside-down stairs and top slabs, or record it in the spec as an accepted difference.

## Resolution

### 2026-12-28T21:57:38Z · @conductor

In tc3-washed-away / tc3-bore-dust.
