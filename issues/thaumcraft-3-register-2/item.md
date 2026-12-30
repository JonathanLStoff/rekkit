---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: register block tint sources for the 16 tallow candles

Body and drip faces have tintindex 0 and no Rust in mods/ uses register_block_tint_sources yet; without it every placed candle is drawn untinted. One Constant layer per block with the contract colour (BlockCandle#b(ym,int,int,int):45-48). src/tallow_candle.rs is still empty.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
