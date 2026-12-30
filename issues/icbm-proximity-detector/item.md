---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-detector-logic
- mod:icbm
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2', '@icbm-content-proximity', '@icbm-signal-disrupter', '@icbm-base-joule']
---

# rustbm: Proximity detector: scan, power and redstone

Pure Rust in src/detector.rs: the every-20-ticks scan of the box min/max around the block (inclusive, each 0..30), the 8 W check, the player and mob rules for each mode and the inverted flag, the consumed power, the redstone output on all sides, and the saved state. Glue in hooks/src/glue/detector.rs: the block, the tile, the 20-tick neighbour update and the packet ids -1 to 5. Done: contract-check is clean for proximity_detector; its level 1 to 7 scenarios pass.

Size: ~150k tokens.
Covers: proximity_detector, frequency_key
Read first: spec Contraption: Proximity detector
Java: TYinGanQi#g, TYinGanQi#handlePacketData, TYinGanQi#a, TYinGanQi#b, BYinGanQi#onUseWrench, BYinGanQi#c, BYinGanQi#b
Files: mods/icbm/src/detector.rs, mods/icbm/hooks/src/glue/detector.rs

## Comments

### 2026-12-28T10:01:10Z · @domain-builder

[domain-builder] partial: Pure proximity detector decision (detector.rs) and listener registry (frequency.rs) written with unit tests; engine and GUI halves open.
Files: mods/icbm/src/detector.rs, mods/icbm/src/frequency.rs
TEST: cargo fmt; cargo clippy --all-targets -- -D warnings: clean; cargo test -q --manifest-path mods/icbm/Cargo.toml: 71 passed. detector.rs: Detector::powered(pos, watts, disabled, bodies) -> bool, with REQUIRED_WATTS 8.0, range 9 default and 30 max, Mode All/Players/Mobs, inverted. The caller zeroes received watts after each check that is not disabled (spec). frequency.rs: Frequency = u16, Listeners add/remove/within per (dimension, frequency). DEFERRED: the block entity (save keys joules, frequency, mode, inverted, min/max), redstone output on all six sides, the energy intake, the 20-tick scan in the glue, the detector GUI (id 4) and the wrench toggle: all engine/GUI, open. Reading taken: a player in Mobs mode falls to the other-body rule (not inverted, so detected), as the spec's wording reads; check against the Java if the spec's intent differs. CORE-NEEDS: rekkit_core has no numeric frequency key; its FrequencyKey is a dye triad (4,096 channels) and cannot hold RustBM's 0 to 9999, so frequency.rs keeps its own Frequency alias.

### 2026-12-28T10:01:13Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
