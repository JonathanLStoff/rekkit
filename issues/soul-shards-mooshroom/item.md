---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
labels:
- step:3
- mod:oxidized_shards
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: the mooshroom in a soul cage has no mushrooms on its back

Vanilla draws them as red mushroom blocks in a separate render layer, not in the mooshroom model. cage_look.rs draws the model only.

## Comments

### 2026-12-28T18:52:30Z · @conductor

Do: the original draws the cage's mob with the game's own renderer, so a caged mooshroom shows its red mushrooms (vanilla: two on the back, one on the head, as the red_mushroom block model). Draw them with the mooshroom, turned and scaled with it. If Horizon has no call that draws a block model from block_entity_submit (make hook-find), report 'horizon: ...' and what you checked; that finishes the ticket too.
Files: mods/oxidized_shards/hooks/src/cage_look.rs. Done when: make agent-gate MOD=oxidized_shards passes. Seeing it in the game is step 8, that does not make this ticket partial.

### 2026-12-28T18:57:18Z · @hook-engineer

[hook-engineer] done: The mooshroom in a soul cage is drawn with its three red mushrooms (two on the back, one on the head), turned and scaled with it. Not yet seen in the game.
Files: mods/oxidized_shards/hooks/src/cage_look.rs
STATUS: done
HOOKS: block_entity_submit (CageLook) -> after the mooshroom's model is drawn, draws minecraft:red_mushroom three times with the host's `block` call, under the model's pose.
GAPS: none; Horizon's BlockEntityDrawContext::block does it.
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo MOD=oxidized_shards test (52 passed) and clippy -D warnings pass.
TO LOOK AT IN THE GAME (step 8): the offsets and angles are vanilla's MushroomCowMushroomLayer and the cow head's pivot (0, 4, -8 texels), written from knowledge of vanilla, not read from a source here. The unit test checks only the mushrooms' heights against the back and head, not their sideways place or turn.

## Resolution

### 2026-12-28T18:57:18Z · @conductor

The mooshroom in a soul cage is drawn with its three red mushrooms (two on the back, one on the head), turned and scaled with it. Not yet seen in the game.
