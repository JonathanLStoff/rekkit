---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a warded block that something removed comes back without its owner

# thaumrust_3: a warded block that something removed comes back without its owner

Played on 2026-12-28 (Horizon 241c96ae1f61). An arcane door hung by the player opens for them. After `horizon-ctl setblock <lower half> minecraft:air` it is back at the next tick, but `data get block` of that half shows no `owner`, `owner_id` or `access` (the upper half still has them), and its owner gets "The door refuses to budge." for ever.

`glue/blocks/warding.rs`: `changed` (`block_changed_by`) keeps `event.old_block_entity.clone().unwrap_or_default()`, and `tick` writes that back: here the engine gave None. Find out when it does (the agent's `setblock`, `/setblock`, `/fill`, an explosion, an enderman, another mod's `set_block`), and make every one of them bring the ward back: read the ward from what still knows it (the other half of a door, the block entity if it still stands when the hook runs, or a record kept when it is placed, edited or loaded). Never put back a block without an owner that had one. Wards and stone (`warded_stone`, glass, the pressure plate with its setting) as well as doors. A released block must still go away.

These scenarios fail on this and the last build; find for each whether it is this fault, another, or the scenario (then give the corrected steps as a follow-up, contracts are not yours):
- `an arcane door something else removed comes back with its owner`
- `arcane door: taken away by a command, it is back a moment later, still open and still its owner's [b]`
- `an arcane pressure plate moves its owner's door and no other's` (the door stays shut and the lamp dark)
- `arcane door: its owner's casting wand on either half takes both and gives one door back [b]` (no door in the inventory)
- `an arcane door keeps its owner and its guests when its chunk reloads`
- `a linked key lets a stranger in, at its own door only`

Play them with `make e2e-mod MOD=thaumrust_3 ONLY=arcane_door,arcane_pressure_plate,warding,iron_arcane_key` (one game at a time).

Also: make `mod held` in `glue/blocks/mod.rs` visible to the crate and use its queue in `golems/lid.rs` in place of the copy there.

Acceptance: a glue test for each way of removal, with and without `old_block_entity`; the scenarios above pass or are answered; `cargo test --locked` in both crates and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/hooks/src/glue/entities/golems, mods/thaumrust_3/src

## Comments

### 2026-12-29T01:17:42Z · @hook-engineer

[hook-engineer] done: A warded block that something removed now comes back with its owner, guests and state even when the engine gives no data with the change; lid.rs uses the shared queue. Five of the six scenarios pass; the sixth (the plate) summons an armour stand, which Horizon never reports as inside a block, and needs corrected steps.
Files: mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs
STATUS: done
CAUSE: the agent's setblock (horizon runtime/blockctl.rs:53, put_block; its fill was not read separately) removes the block entity before the write and does not stash it, so block_changed_by gets old_block_entity None. From reading the engine: /setblock stashes the data (commands/mod.rs place_state), a bulk edit saves it (block_edits.rs), and any other write through the level reads it from the entity that still stands (block_change_cause.rs). Explosion, enderman and mod writes were not traced one by one.
HOOKS: block_entity_on_load and on_chunk_unloaded (new, on the warded block entity) -> keep and drop a record of each loaded ward's data; every edit by the glue updates it. block_changed_by -> uses the engine's data, else the record; a released block is not queued; the first of two that went from one place in a tick is the one put back. level_tick_post -> puts them back, through held::Queue. The other half of a door is not used as a source: each half has its own record.
LIMIT: a ward changed by /data and then removed by the agent's setblock in the same load comes back as it was before the /data, as nothing tells the mod of that change.
TESTS: the glue tests cover removal with and without the engine's data for door, stone, glass and plate, for both halves of a door, a released block, two removals from one place and an unload. They do not run one test per cause (command, explosion, enderman, mod): the code never reads the cause, only whether data came. In the game only the agent's setblock and /fill were played; /setblock, an explosion, an enderman and another mod's set_block were not.
SCENARIOS (make e2e-mod, before the fix 60 errors, after it 28):
- 'an arcane door something else removed comes back with its owner': this fault; passes.
- 'arcane door: taken away by a command, it is back a moment later...[b]': this fault; passes.
- 'an arcane door keeps its owner and its guests when its chunk reloads': failed before on 'no face of block is visible' at the second door, passes after; that is where the player stands, not the ward.
- 'a linked key lets a stranger in, at its own door only': the same aim failure before (the key then hit the first door), passes after. It may come back, see the follow-up.
- 'arcane door: its owner's casting wand on either half...[b]': passed in both runs; the missing door in the inventory did not reproduce.
- 'an arcane pressure plate moves its owner's door and no other's': still fails, the scenario: see the follow-up. The [b] scenarios that press the owner's and a stranger's plate with an item beside a door pass.
- also fixed by this: 'warding B: stone, glass, door and plate all come back from air and from stone...' and 'a linked iron key lets one stranger in and is spent; the door comes back with its guest...'.
The run as a whole still fails on scenario steps, on one harness connection error (os error 10048) and on 8 game log lines; those shown are engine warnings (shaders, a particle name).
GAPS: horizon: the agent's setblock loses the block entity's data for block_changed_by; horizon: armour stands never fire entity_inside.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked: mod crate pass, hooks crate 613 pass.

## Resolution

### 2026-12-29T01:17:42Z · @conductor

A warded block that something removed now comes back with its owner, guests and state even when the engine gives no data with the change; lid.rs uses the shared queue. Five of the six scenarios pass;
