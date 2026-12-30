---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:hook-engineer
---

# rustbm: Camouflage glue and the spikes' drop

## Description

## Comments

### 2026-12-28T11:03:38Z · @hook-engineer

[hook-engineer] partial: Camouflage wrench (face toggle, sneak isYing storage) and spike drop queue written, but rustbm hooks do not compile yet (6 errors); copy and draw not done.
Files: mods/icbm/hooks/src/glue/contraption.rs, mods/icbm/hooks/src/glue/camouflage.rs, mods/icbm/hooks/src/lib.rs (one line: glue::contraption::tick in level_tick_post, outside the owned list, needed for the drop)
{"HOOKS": "BlockPart tick_block (spike) -> queue drop; level_tick_post -> contraption::tick -> Game.pop_resource one item per spike; BlockPart use_item_on (camouflage wrench) -> toggle_face on hit.face or isYing on sneak; BlockEntityPart block_entity / block_entity_update_tag (camouflage state in block entity nbt).", "CHECK": "make check-mods MOD=rustbm pass; cargo clippy -D warnings FAIL (6 errors, below); cargo fmt applied to the two glue files.", "clippy_errors": ["glue/mod.rs:5 `mod contraption;` is private, lib.rs calls glue::contraption::tick (fix: `pub mod contraption;` in glue/mod.rs, not owned)", "glue/camouflage.rs: Part implements BlockEntityPart but not BlockPart (fix: merge Wrench into Part, one impl BlockPart with use_item_on, register Part as both)", "glue/camouflage.rs:58 Direction::offset() not found on mod_api::Direction (find the real face-vector accessor used by mods/buildrust pipe_kit.rs:747-749, which uses side.offset() via its own import)", "glue/contraption.rs:58 Game not imported (add `use crate::Game;`)", "glue/contraption.rs:105 LevelDimension has no dimension_id() (tick_block event.dimension; LevelRef has dimension_id() as explosive.rs:240 uses; get the id from the event or a LevelRef)"], "not_done": ["CAMOUFLAGE COPY (right click with block): not done. Precedent tried: rustpower_2 covers / buildrust pipe_kit facade read the item id; copyable() needs opaque and render type of the held block, and the only read found is BlockStates is_solid_render(state) (horizon block_states.rs:517), which needs a BlockState for the held id; no id-to-state lookup found in rekkit_hooks/src/game.rs.", "CAMOUFLAGE DRAW (glass faces and copied look): not done. Precedent tried: rustpower_2 covers.rs:196 draw uses BlockEntityDrawContext::item; for per-face sprites horizon draw.rs:671 cube with CubeFace (fields not read). The glass sprite name would be block/glass.", "isYING COLLISION: stored in block entity nbt, but no effect. Precedent tried: rustpower_2 tubes update_shape (lib.rs:240) is a block-state shape, not block-entity; horizon collision is per state (block_states.rs:201 block_state_collision, host/client_view.rs:9). A block entity cannot switch collision without a block-state property, and the contract camouflage.json has no state property."], "conductor": "The three 'engine gaps' were wrong; the conductor finished copying, drawing, collision, EMP and the spike drop. Not yet run in game."}
