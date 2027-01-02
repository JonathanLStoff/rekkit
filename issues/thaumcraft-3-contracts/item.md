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

# thaumrust_3: contracts of the 16 tallow candles and flux_goo should name the animated strips

In planning/mods/thaumrust_3.contract, change faces.all from ss_core.png#67 to thaumcraft/resources/at_candle.png#0 in the 16 *tallow_candle.json files, and from ss_world.png#15 to thaumcraft/resources/at_fluxgoo.png#0 in flux_goo.json. The original overwrites those still sprites with the strips at run time. Tested on a scratch copy: it clears all 102 new contract-check lines. Not an asset-smith path.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
