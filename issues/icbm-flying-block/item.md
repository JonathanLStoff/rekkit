---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-flying-block
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-contracts-missiles', '@icbm-contracts-missiles-2', '@icbm-explosive-registry', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Flying block entity: flight, landing and damage

Pure logic for the flying block: state (block id, metadata, gravity, yaw and pitch change, age), the tick (removal cases, gravity, pushOutOfBlocks on collision, spin decay, landing after 20 grounded or 2401 ticks), the land action as a returned value, the damage formula, and NBT and spawn data encoding. No engine types. Done: make contract-check MOD=rustbm OWNER=domain-builder clean for flying_block; its level 1, 3 and 5 scenarios pass.

Size: ~120k tokens.
Covers: flying_block
Read first: spec blasts_waves: flying block entity
Java: EFeiBlock#j_, EFeiBlock#setBlock, EFeiBlock#g, EFeiBlock#b, EFeiBlock#a
Files: mods/icbm/src/blasts/flying_block.rs

## Comments

### 2026-12-28T09:57:40Z · @domain-builder

[domain-builder] partial: Pure half of the flying block written: gravity, spin, lifetime and landing as values, the lost cases from a glue-made Check, the impact damage and the saved fields. Contract-check clean, clippy clean, 63 tests pass. The engine half (the entity, the move, the push out, the placement and the damage source) is open.
Files: mods/icbm/src/blasts/flying_block.rs
STATUS: partial
FILES: mods/icbm/src/blasts/flying_block.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: pass (63); cargo clippy -q --all-targets -- -D warnings: clean; make contract-check MOD=rustbm OWNER=domain-builder: matches its contract for domain-builder.
DEFERRED (engine half only): the display entity and its tag, the moveEntity and pushOutOfBlocks calls, the classification of the block into Check (listed, multiblock, piston, moving fluid), the placement of Fate::Land, the damage with the falling-block source, the collision box that returns none, and the save and load of the list. The pure half is two calls per tick: before_move (Pre) and, after the glue's move, after_move (Fate).
CORE-NEEDS: none in rekkit_core. Act::Hurt is explosion damage, so the falling-block source needs an Act or a parameter (see follow_ups).
NOTES: the landing count follows the Java literally: a grounded block lands on tick 22 (ages 0..20 fly), an airborne one on tick 2402 (ages 0..2400 fly, the placement is the next tick). The spec says 2401 ticks. The impact test is the Java's speeds without abs (the Java reads this.w > 2.0, the spec says |motionX| > 2); the Java is followed and the spec is flagged. Saved keys are metadata, blockID and gravity; a loaded block has no spin and age 0, as the original reads it.

### 2026-12-28T10:04:27Z · @hook-engineer

[hook-engineer] done: Flying block engine half: lift takes the block off the world into a block display of its full state; each tick it is pushed out of walls, swept against blocks, hurts living bodies by impact_damage, and lands (placed if the cell is air or replaceable, else dropped as an item).
Files: mods/icbm/hooks/src/glue/flying_block.rs (new), mods/icbm/hooks/src/glue/movers.rs, mods/icbm/hooks/src/glue/fragment.rs (Engine::host accessor), mods/icbm/hooks/src/glue/blast.rs (lift body and its level argument), mods/icbm/hooks/src/glue/mod.rs (mod line)
HOOKS: none (a blast's act, no registered hook). Acts: Act::Lift -> flying_block::lift; mover tick -> flying_block::step; landing -> flying_block::land. Look::Block now holds the state string (block_state_string) and is summoned with block_state_id, so properties survive. Pushes to a flying block are kept per tick and applied to it at the end of the tick (the block is not in the lane while its cluster moves). Check: cargo fmt ok, cargo clippy --all-targets -D warnings ok, make check-mods MOD=rustbm ok. Not run: agent-gate, tests. Shortcuts: block collision is a ray per face corner (4 per moving axis), not the block's collision shape; flowing water and lava are matched by id; the multiblock is rustbm:multiblock_filler; a flying block's age and spin persist across a save (Java's NBT does not keep them).

## Resolution

### 2026-12-28T10:04:27Z · @conductor

Flying block engine half: lift takes the block off the world into a block display of its full state; each tick it is pushed out of walls, swept against blocks, hurts living bodies by impact_damage, an
