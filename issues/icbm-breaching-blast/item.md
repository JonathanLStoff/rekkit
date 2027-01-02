---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-breaching
- mod:icbm
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-blast-core']
---

# rustbm: Breaching blast: layered drill

Breaching kind: up to 8 layers along the source direction (DOWN by default), each a radius-4 shell blast at power 3.5 with the drop-then-k removal order; stop at blocks above the cap and at force fields. Done: level 3 scenarios pass for stop conditions and layer count.

Size: ~45k tokens.
Covers: blast_breaching
Read first: spec blasts_basic: breaching blast
Java: ExTuPuo#doBaoZha
Files: mods/icbm/src/blasts/breaching.rs

## Comments

### 2026-12-28T09:24:53Z · @domain-builder

[domain-builder] partial: Breaching blast written: up to 8 layers dug one block a step along the given direction, each a 16-cube shell at power 2.0 with hurt_bodies radius 2.0 power 3.5 and the drop-then-callback removal; sound random.explode volume 5.0 at the start. Force-field stop is not done.
Files: mods/icbm/src/blasts/breaching.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: 23 pass. CLIPPY: -D warnings pass. make contract-check MOD=rustbm OWNER=domain-builder: matches. DEFERRED: stop at force-field blocks (spec's IForceFieldBlock check): the Cell has no force-field flag and no force-field block id is in the outline or contracts, so no check is written. Constructor shape: new(step: Pos, cap: f32). step is the unit dig direction (DOWN = [0,-1,0]; the glue passes the source's rotation for IRotatable sources); cap is obsidian's explosion resistance as the source sees it (no Ground method gives it). Both must be passed again when a saved blast is rebuilt. Sound name is the 26.4.1 id entity.generic.explode. Unloaded block (None) in a drill check stops the dig. CORE-NEEDS: none.

### 2026-12-28T09:24:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
