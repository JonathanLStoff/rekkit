---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-xpshower
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-xpshower-data', '@openblocks-xpshower-contract', '@openblocks-xpshower-contract-2', '@openblocks-xpjuice-fluid', '@openblocks-xp-orb']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpshower: buffer, redstone, orb spawn, spray and model

Buffer: 1000 mB of xpJuice only. On when no redstone signal reaches it (recomputed on placement and on each neighbour change; any signal turns it off). Each server tick with ticks % 3 == 0 while on: fill from the block behind it (its back wall), taking up to the buffer's whole free space per cycle, as the original does (the Java's floor of 50 under Math.max; kept, see the open question). Then xp = floor(buffer / 20), drain xp x 20, and split the xp into orbs: every step takes the vanilla split value, at least 1 point, so the loop always ends (the hazard), and spawns an xp_orb_no_fly at (x + 0.5, y, z + 0.5). particleSpawnerActive when an orb spawned; synced every tick. Client: liquid spray with xpJuice (0.4 and 0.7 spread) for 10 ticks after the last spawn, the count by the particle setting. Model: two boxes (pipe 2 x 1 x 9 pixels at y 7, nozzle 2 x 1 x 2) on a 32x32 texture, rotated by the facing. Done: the shower's scenarios pass at their levels; the spawn loop cannot spin.

Size: ~110k tokens.
Covers: xpshower
Read first: spec XP shower (block `xpshower`)
Java: TileEntityXPShower#trySpawnXpOrbs, BlockXPShower, ModelXPShower, TileEntityXPShowerRenderer
Files: mods/openblocks/src/xp/xpshower.rs, mods/openblocks/src/xp/xpshower_render.rs, mods/openblocks/hooks/src/xp/xpshower.rs

## Comments

### 2026-12-30T08:02:04Z · @domain-builder

[domain-builder] done: The xp shower takes xp juice from the tank behind it, keeps what is left over, and stops on a redstone signal.
Files: mods/openblocks/src/xp/xpshower.rs, mods/openblocks/src/xp/xpshower_render.rs, mods/openblocks/hooks/src/xp/xpshower.rs, mods/openblocks/hooks/src/xp/xp_orb_no_fly.rs
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Contract xpshower.json: 7 of 8 passed as written (xpN). The eighth, 'facing east fills', fails because the player standing beside it picks the orbs up; as spectator it passed (xpN, xpO). Also passed (xpN): the shower's orbs fall on a drain below and come back as 20 mB a point, no shower on a floor, the recipe. TWO DIFFERENCES FROM JAVA, on purpose: the redstone signal is asked each cycle, because Java does not save it and a loaded shower stayed off until a neighbour changed; and only xp juice is taken from behind, where Java could take another fluid and lose it. LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: The spray's look. SHARED FILES: none. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK. DEFERRED: none. CORE-NEEDS: none

## Resolution

### 2026-12-30T08:02:04Z · @conductor

The xp shower takes xp juice from the tank behind it, keeps what is left over, and stops on a redstone signal.
