---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_big-nuclear
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-blast-entity', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Nuclear blast (ExYuanZi)

Ray list of about 24000 rays, 501 per tick, per-ray power and block removal, removal list applied at the end, damage 200000 in radius 35. Done: level 3 scenarios for blast_nuclear pass; the crater matches the Java.

Size: ~150k tokens.
Covers: blast_nuclear
Read first: spec blasts_big: nuclear blast
Java: ExYuanZi#baoZhaQian, ExYuanZi#doBaoZha, ExYuanZi#baoZhaHou
Files: mods/icbm/src/blasts/nuclear.rs

## Comments

### 2026-12-28T09:42:26Z · @domain-builder-pro

[domain-builder-pro] done: Nuclear blast (ExYuanZi) written in blasts/nuclear.rs: 2*110^2 rays built on first cast, 501 rays a call with a saved cursor, crater removed as the last phase of step, then damage and the decay and mutation Next acts.
Files: mods/icbm/src/blasts/nuclear.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml nuclear -> 2 passed (ray count 24200; bedrock stops every ray, 49 Again calls, no Remove). CLIPPY: cargo clippy -q --all-targets -- -D warnings -> no errors. FMT: cargo fmt run. DEFERRED: ring and final smoke particles (client-only, gated by high graphics; no Act fits a client-only draw). DECISIONS: start does damage (destroy items true, the 4-argument form) and the start sound only; step builds the ray list when it is empty, so a reload works. Removal uses drops 0.0 because the original sets the block to air with no drop. Ray at index 500k is cast twice, as the inclusive bound is kept. Bedrock and obsidian are compared by registry id because Cell has no kind field.

## Resolution

### 2026-12-28T09:42:26Z · @conductor

Nuclear blast (ExYuanZi) written in blasts/nuclear.rs: 2*110^2 rays built on first cast, 501 rays a call with a saved cursor, crater removed as the last phase of step, then damage and the decay and mu
