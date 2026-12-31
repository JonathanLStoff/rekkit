---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# contract-check cannot find thaumcraft/resources/ss_core.png for the tallow candle faces

30 face lines on blue, brown, green, red and black tallow candles (and the same on earlier candles) stay open: 'no thaumcraft/resources/ss_core.png in the archives of asset-map.json'. The archive entry or the contract's sprite path needs fixing before the faces can be verified. Possibly already filed from candles-7/8.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.
