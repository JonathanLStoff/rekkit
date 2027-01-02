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

# thaumrust_3: use the animated strips for flux goo, tallow candles, infused stones, the Thaumometer needle and the essentia phial

Models still name the still sprites. block/tallow_candle.png is ss_core.png#67, a magenta checkerboard placeholder the original overwrites at run time, so candles look wrong until switched. Either point the models at thaumrust_3:animated/<name> (that folder probably needs an atlases/*.json source: the mod has none, and vanilla atlases stitch only block/ and item/), or put the strips at the existing block/ and item/ paths. contract-check compares against the still sprite, so it may need to accept the strips.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-art-2.
