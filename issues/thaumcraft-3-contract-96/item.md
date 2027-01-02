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

# thaumrust_3: contract-check texture mismatches on tallow candles, flux_goo and magic_mirror

108 asset-smith lines: tallow_candle is not ss_core.png#67, flux_goo_all is not ss_world.png#15, magic_mirror is not ss_core.png#112. Someone must decide per block whether the texture is wrong or the difference is deliberate; I did not investigate.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
