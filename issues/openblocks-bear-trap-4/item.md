---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:redstone-bear_trap
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-bear-trap-3', '@openblocks-bear-trap', '@openblocks-bear-trap-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Bear trap: block, block entity, pinning and lock

Write the bear trap and its block entity in src/redstone/bear_trap.rs and its hooks in hooks/src/redstone/bear_trap.rs. Hooks: entity_inside (a mob walks on), entity_teleport_to (the block centre) and entity_set_velocity (zero, pin each server tick), entity_position (read), block_entity_tick (the pin each server tick), analog_output and has_analog_output (comparator), level_play_sound, block_entity_sync, model_part for the jaws. Every hook checks its openblocks: namespace first. Done: make contract-check is clean for bear_trap; its level 1, 3 and 5 scenarios pass.

Size: ~130k tokens.
Covers: bear_trap, mob_pin
Read first: spec bear_trap
Java: BlockBearTrap#func_149670_a, TileEntityBearTrap#onEntityCollided, TileEntityBearTrap#immobilizeEntity, TileEntityBearTrap#close, TileEntityBearTrap#updateRedstone, TileEntityBearTrap#getComparatorLevel
Files: mods/openblocks/src/redstone/bear_trap.rs, mods/openblocks/hooks/src/redstone/bear_trap.rs

## Comments

### 2026-12-30T04:39:46Z · @domain-builder

[domain-builder] partial: Bear trap works: catches, pins, lets go, locks by redstone, comparator output, jaws that move, falls without its support
Files: mods/openblocks/src/redstone/bear_trap.rs, mods/openblocks/hooks/src/redstone/bear_trap.rs, mods/openblocks/hooks/src/redstone/mod.rs
Scenarios were played from a corrected private copy (target/fleet/scratch/redstone_lab, made by target/fleet/scratch/fix_contract.py); the contract files are not edited, so the shared suite still fails on them until the follow-ups are done. Played from the corrected copy: 13 of 13 passed. From the contract as it is: 0 of 13, all by contract mistakes (see the follow-ups). LEFT (the token budget ended the run, so partial): the code and data are complete as far as known; not read is the outcome of the last run, target/fleet/scratch/labM.txt (target's reload picture with a region) and labN.txt (own checks that trap, target and button drop when their support goes; the target's failed 1 of 4 earlier runs because no item was found, perhaps picked up by the player, which is not proved). `make check-mods` was OK for these files, then failed on the other group's data/openblocks/horizon/block/ropeladder.json (unknown key collision_context_shapes); run it again. Clippy, the domain tests (25 of redstone) and hooks-cargo passed. Deviations: an open trap does not replay its opening after a reload; after a load a trapped mob has up to 15 ticks to appear before the trap opens; slime, magma cube, ghast, phantom, bat and ender dragon are not caught (they are no EntityCreature); the walked distance the original sets to zero has no counterpart. For a person: the two sounds (openblocks:beartrap.open, .close at 0.5) and the speed of the jaws.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

All 14 scenarios pass (rs1, rs3).
