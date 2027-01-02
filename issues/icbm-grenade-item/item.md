---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:carriers-grenades
- mod:icbm
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-blast-entity-2', '@icbm-contracts-carriers', '@icbm-contracts-carriers-2']
---

# rustbm: Grenade item and entity: throw, dispense, fuse

Build the 7 <kind>_grenade items (damage = kind id, stack 64) and the grenade entity (id 56): throw from the eye, heading noise, bounce and drag, fuse max(60, kind fuse), dispenser throw without the ban check. Done: make contract-check clean for the grenade items and grenade; their L2 and L3 scenarios pass.

Size: ~120k tokens.
Covers: condensed_grenade, shrapnel_grenade, incendiary_grenade, chemical_grenade, anvil_grenade, repulsive_grenade, attractive_grenade, grenade
Read first: spec Carriers: grenade
Java: EShouLiuDan#setThrowableHeading, EShouLiuDan#j_, ItShouLiuDan#a, EShouLiuDan#EShouLiuDan
Files: mods/icbm/src/grenade.rs, mods/icbm/hooks/src/glue/grenade.rs

## Comments

### 2026-12-28T09:57:43Z · @domain-builder

[domain-builder] partial: Pure grenade flight written (throw, dispense, flight with drag, gravity and ground halving, fuse max(60, kind fuse), explosion as Act::Next of What::Kind). Engine halves (items, entity, glue, ban check, drops) are open.
Files: mods/icbm/src/grenade.rs
Checks: cargo fmt done; clippy --all-targets -D warnings clean for grenade.rs; cargo test: grenade test (thrown speed 0.9, explodes on tick 61 as Kind::Condensed) passes; the one failing test is blasts::anti_gravitational::tests::lifts_only_bodies_below_the_top_and_not_floating_blocks, another worker's file, not touched. Grenade kinds are ids 0 to 6 (has_grenade). Open, engine halves: hooks/src/glue/grenade.rs (not written), the 7 <kind>_grenade items (stack 64, damage = kind id), the grenade entity id 56 with its mover, the banned-region check at throw (chat line, else an EntityItem with pickup delay 10), dispenser throw with the same heading, and saves. Pure simplifications: the ground and walls use one ray per axis (y, then x, then z) instead of the game's box push-out; the per-tick smoke of the kind (onYinZha) is not emitted. make contract-check not run (the L2 and L3 scenarios need the glue).

### 2026-12-28T10:04:45Z · @hook-engineer

[hook-engineer] partial: Not started: turn limit (25) reached on icbm-flying-block; no grenade code written.
Brief read (contract scenarios L1-L7 for 7 kinds plus grenade entity id 56). Pure half mods/icbm/src/grenade.rs not yet read. Next: read grenade.rs, carriers spec lines 160-178 for the sound, write glue/grenade.rs on movers.rs (Look::Item with the item's look, MoverData variant), item use and dispenser hooks. Guard on rustbm: ids. Check: cargo fmt, clippy -D warnings for mods/icbm/hooks.

### 2026-12-28T10:04:45Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
