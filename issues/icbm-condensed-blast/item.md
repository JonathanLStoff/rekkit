---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-condensed
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Condensed blast

Condensed kind on the core: radius 2 damage at power 10 for entities within 4 blocks, the shell ray for blocks, sound random.explode volume 4.0. Done: its level 3 scenarios pass (blocks removed match the ray, damage by distance).

Size: ~40k tokens.
Covers: blast_condensed
Read first: spec blasts_basic: condensed blast
Java: ExYaSuo#doBaoZha, ExYaSuo#getRadius, ExYaSuo#getEnergy
Files: mods/icbm/src/blasts/condensed.rs

## Comments

### 2026-12-28T09:24:54Z · @domain-builder

[domain-builder] done: Condensed blast written: 16-cube shell ray field at power 2.0, then random.explode sound (entity.generic.explode, volume 4.0, pitch from two randoms) and hurt_bodies radius 2.0 power 10.0, then the removal pass; one call returning Done, phase kept across Pause.
Files: mods/icbm/src/blasts/condensed.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: pass (2 tests: pauses across ticks then one sound; empty budget pauses before the sound). CLIPPY: cargo clippy -q --all-targets -- -D warnings: pass. FMT: cargo fmt applied. DEFERRED: none in this slice (getMissileName, getMinecartName, init are out of scope per the ticket). CORE-NEEDS: none. Drop order: removal uses drop_first=false (Java calls the destroyed callback k before the drop a). Sound name is the 26.4.1 id entity.generic.explode, not random.explode.

## Resolution

### 2026-12-28T09:24:54Z · @conductor

Condensed blast written: 16-cube shell ray field at power 2.0, then random.explode sound (entity.generic.explode, volume 4.0, pitch from two randoms) and hurt_bodies radius 2.0 power 10.0, then the re
