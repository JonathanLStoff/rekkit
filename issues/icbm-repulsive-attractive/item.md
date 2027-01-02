---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-push
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Repulsive and attractive blasts

Repulsive and attractive kinds: the shell block blast with radius 20 push (not getRadius 16); push modifier (1-r)*3 outward, r*4 inward; set the velocity-changed flag. Done: level 3 scenarios pass for push direction and falloff at both kinds.

Size: ~40k tokens.
Covers: blast_repulsive, blast_attractive
Read first: spec blasts_basic: repulsive and attractive blasts
Java: ExTuiLa#doBaoZha, ExTuiLa#pushEntities
Files: mods/icbm/src/blasts/repulsive.rs, mods/icbm/src/blasts/attractive.rs

## Comments

### 2026-12-28T09:24:59Z · @domain-builder

[domain-builder] done: Repulsive (ID 5) and attractive (ID 6) blasts written: shared Shove blast in repulsive.rs, attractive.rs builds it pulled. clippy clean, 3 unit tests pass.
Files: mods/icbm/src/blasts/repulsive.rs, mods/icbm/src/blasts/attractive.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml -- blasts::repulsive blasts::attractive -> 3 passed. CLIPPY: cargo clippy -q --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings -> exit 0. DEFERRED: none. Shared code: repulsive.rs holds pub struct Shove(pulled) and pub(super) fn shove, PUSH_RADIUS 20.0; Repulsive and Attractive wrap it. Push acts: the glue must set the entity's velocity-changed flag when it applies Act::Push (the original's isAirBorne = true). An entity exactly at the centre gets NaN motion, as the spec keeps it (flagged in Quirks). Sound name entity.generic.explode, as condensed. CAUTION: running cargo fmt on the crate also reformatted mods/icbm/src/blasts/mod.rs (formatting only, not edited by hand); the glue owner should check it. CORE-NEEDS: none.

## Resolution

### 2026-12-28T09:24:59Z · @conductor

Repulsive (ID 5) and attractive (ID 6) blasts written: shared Shove blast in repulsive.rs, attractive.rs builds it pulled. clippy clean, 3 unit tests pass.
