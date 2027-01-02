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

# thaumrust_3: a piston pushes a tallow candle instead of breaking it

Low. Owner: content-author. The 16 candle files in content/data/thaumrust_3/horizon/block (tallow_candle.json and the coloured ones) use the minecraft:glass template and set no push_reaction, and glue tallow_candle.rs has no piston_push_reaction. Java BlockCandle:13 has material circuits, which a piston breaks with its drop. Fix: "push_reaction": "POPPED" in the properties of all 16.

## Resolution

### 2026-12-28T21:57:38Z · @conductor

In tc3-washed-away / tc3-bore-dust.
