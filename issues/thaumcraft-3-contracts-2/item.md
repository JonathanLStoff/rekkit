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

# thaumrust_3: contracts of the 16 tallow candles and flux_goo name still sprites, not the animated strips

102 contract-check lines. In planning/mods/thaumrust_3.contract, *tallow_candle.json should say at_candle.png#0 for ss_core.png#67, and flux_goo.json at_fluxgoo.png#0 for ss_world.png#15 (target/ct.py makes this change in a scratch copy).

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
