---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-shards
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-fragment-entity']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Shrapnel, anvil and fragmentation sprays

The three sprays: grid counts 30, 20, 15 (halved for grenades, integer division), 360 / amount rotation as int, the nudge and heading per fragment. Anvil fragments set the anvil flag; fragmentation sets the explosive flag. Done: level 3 scenarios pass for counts (900, 400, 225) and grenade halving.

Size: ~60k tokens.
Covers: blast_shrapnel, blast_anvil, blast_fragmentation
Read first: spec blasts_basic: shrapnel, anvil and fragmentation blasts
Java: ExQunDan#doBaoZha, ExQunDan#getRadius
Files: mods/icbm/src/blasts/shrapnel.rs, mods/icbm/src/blasts/anvil.rs, mods/icbm/src/blasts/fragmentation.rs

## Comments

### 2026-12-28T09:42:28Z · @domain-builder

[domain-builder] done: Shrapnel, anvil and fragmentation sprays done on one shared Spray (grid 30/20/15, halved for grenade, 900/400/225 and 225/100/49); Act::Fragment has no explosive flag, so the fragmentation explosive part is not carried.
Files: mods/icbm/src/blasts/shrapnel.rs, mods/icbm/src/blasts/anvil.rs, mods/icbm/src/blasts/fragmentation.rs
FILES: shrapnel.rs, anvil.rs, fragmentation.rs. TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml -> 17 passed (4 are new: grid counts and grenade halving, pause resume, anvil flags, fragmentation burning); clippy --all-targets -D warnings clean. DEFERRED: explosive flag for fragmentation (spec: each fragment explodes size 1.5 on hit), Act::Fragment has no field for it. CORE-NEEDS: none. Coordinator: Act::Fragment has the explosive flag, blast_of has the three kinds, an explosive fragment that never landed explodes where it is.

## Resolution

### 2026-12-28T09:42:28Z · @conductor

Shrapnel, anvil and fragmentation sprays done on one shared Spray (grid 30/20/15, halved for grenade, 900/400/225 and 225/100/49); Act::Fragment has no explosive flag, so the fragmentation explosive p
