---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-sprinkler-rates
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-sprinkler-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sprinkler: rates, chances and fertilise cell as pure Rust

Pure Rust: the cadence checks (bonemeal every 600 ticks, water every 20, fertilise 1 in 500, or 1 in 200 with bonemeal) where a rate or chance of 0 means never (decided); the effective range clamped to 0 or more; the fertilise cell pick: x and z in -r..=r and y in -1..=1 around the sprinkler. Done: unit tests for rate 0 (never), the cadence with a tick counter, and the cell bounds pass.

Size: ~50k tokens.
Covers: sprinkler
Read first: spec sprinkler
Java: TileEntitySprinkler
Files: mods/openblocks/src/machines/sprinkler_rates.rs

## Comments

### 2026-12-31T00:33:03Z · @domain-builder

[domain-builder] done: Rates, chances and cells, unit-tested and played
Files: mods/openblocks/src/machines/sprinkler_rates.rs, mods/openblocks/src/base/config.rs
Build 2 = native-050b304-c4070c8440bf (build 1 failed to compile). Runs: s31 22/22 trials; s32 contract's undrawn 7/11, the 4 others fail only because the harness takes more ticks than they allow, corrected as 'cc fix ...' and passed in s34 4/4; s33 drawn 5/6 (the 6th: a wrong word for the closed screen in my own trial), passed in s35 3/3. Trials: planning/mods/openblocks.contract/zz_sprinkler.json (32); 'the block close by ... and in a slot' was played in s33 under the name '... and in slot and hand'. cargo test 753+1 and clippy on both crates clean, check-mods OK. config.rs: a rate of 0 is now kept and means never. The live chances 500 and 200 were not measured, only chances of 0 and 1 set in the settings, and the arithmetic in unit tests.

## Resolution

### 2026-12-31T00:33:03Z · @conductor

Rates, chances and cells, unit-tested and played
