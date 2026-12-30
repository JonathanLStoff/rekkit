---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-rules
- mod:balkons_weaponmod
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6', '@balkons-weaponmod-scaffold']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Entity rules in the domain crate: flight, damage, tether, cannon, dummy

Pure Rust, no engine types, random numbers from rekkit_core's XorShift64. flight.rs: a `Kind` per projectile (speed, spread, drag, gravity and its speed threshold, shake, aims or not), launch heading, one tick's motion, bounce, loose, ricochet off stone and iron, stuck lifetime. hits.rs: damage of each kind (bullet, pellet, bolt, dart, javelin with critical, ball 30, dynamite 2, flail by material). tether.rs: the flail's point, pull and end of swing. cannon.rs: empty, loading (100 ticks, the sound ticks), loaded; damage sum, decay, break, drop chances. dummy.rs: durability, rocking sum, leather count. Needs the scaffolded crate; lib.rs only gets the mod lines. Done: the crate builds and the numbers match the spec sections 'Musket bullet entity' to 'Training dummy entity'.

Size: ~150k tokens.
Covers: projectiles
Read first: spec Projectile flight, Flail ball entity, Cannon: loading and firing, Cannon: damage, drops and movement, Training dummy entity
Java: WM_EntityProjectile#setArrowHeading, WM_EntityFlail#returnToOwner
Files: mods/balkons_weaponmod/src/flight.rs, mods/balkons_weaponmod/src/hits.rs, mods/balkons_weaponmod/src/tether.rs, mods/balkons_weaponmod/src/cannon.rs, mods/balkons_weaponmod/src/dummy.rs, mods/balkons_weaponmod/src/lib.rs

## Comments

### 2026-12-30T02:59:39Z · @domain-builder-pro

[domain-builder-pro] done: Entity rules of the ten projectiles, the cannon and the training dummy as pure Rust: flight, hits, tether, cannon, dummy.
Files: mods/balkons_weaponmod/src/lib.rs, mods/balkons_weaponmod/src/flight.rs, mods/balkons_weaponmod/src/hits.rs, mods/balkons_weaponmod/src/tether.rs, mods/balkons_weaponmod/src/cannon.rs, mods/balkons_weaponmod/src/dummy.rs
STATUS: done. TEST: cargo clippy --all-targets -D warnings pass; cargo test pass (0 tests, none asked for); numbers checked by a throwaway program in target/fleet/scratch/balkons-weaponmod-entity/check (bullet 24/23/22, bolt 16-17 by hand and 18-22 dispensed, pellet 5 ticks, cannon loaded on tick 101 with sounds on ticks 21/31/41/61, cannon stands a 5.5-block fall and breaks at 6, dummy stands 24 and breaks at 25, bolt lies 800 ticks, knife whirs on ticks 4/7/10). No game run. DEFERRED: seat and aim of the rider, sounds of the cannon's own shot, explosions, melee knockback and setting names belong to other tickets. Two bugs ported right: an iron ricochet starts at the hit point, and a pellet's firing spot is a field to save. CORE-NEEDS: XorShift64 has no fraction or gaussian; small private helpers are used here.

## Resolution

### 2026-12-30T02:59:48Z · @conductor

Entity rules of the ten projectiles, the cannon and the training dummy as pure Rust: flight, hits, tether, cannon, dummy.
