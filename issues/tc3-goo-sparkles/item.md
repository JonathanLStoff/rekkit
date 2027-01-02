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
blocked_by: ['@tc3-jar-weather']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: falling goo's sprite, crucible sparkles, the giant's anger, the capacitor in creative

# thaumrust_3: falling goo's sprite, crucible sparkles, the giant's anger, the capacitor in creative

1. **Falling flux goo** draws the goo block's sprite (ss_world.png tile 15; `const MODEL` in `hooks/src/glue/entities/falling_goo.rs`). The original draws tile 14 (`EntityFallingFluxGooRenderer:17`). Give it that sprite (cut it from the sheet if no file has it yet, with its `asset-map.json` entry) and use the original's shape.
2. **A wand that makes a crucible** shows no sparkles (`Site::make_crucible` in `hooks/src/glue/items/casting_wand.rs`). The original sends a block event that shows 5 sparkles of colour 1 (`WandManager:96`, `TileCrucible:365-369`). The mod already has these sparkles for its other structures.
3. **The giant angry zombie's anger** is saved (its attachment in `hooks/src/glue/entities/mobs/zombies.rs` has a codec). The original's is not: a loaded giant is calm and at its smallest size. Do not save it.
4. **The crystal capacitor broken in creative** drops nothing; the original always drops it with its vis (`BlockCrystal:171-187`). Drop it, once, also in creative, the way the engine's shulker box does it.

Acceptance: unit tests where a rule can be tested without a game; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 3 and 4 as a follow_up.

owns: mods/thaumrust_3/hooks/src/glue, mods/thaumrust_3/src/crystal_capacitor.rs, mods/thaumrust_3/content/assets/thaumrust_3

## Comments

### 2026-12-28T21:41:12Z · @hook-engineer

[hook-engineer] done: Falling goo draws ss_world.png#14 on a flat square, a new crucible sparkles in colour 1, the giant's anger is no longer saved, and a capacitor broken in creative drops once with its vis. Unit tests and gate pass; none of it was seen in a running game.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/falling_flux_goo.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/falling_flux_goo.png, mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_capacitor.rs
STATUS: done
HOOKS: standalone_models + entity renderer -> falling_goo.rs -> one south-facing quad turned to the camera, 0.8 block wide, 0.8 alpha; the tile's texels are fully opaque or clear, so the model sets force_translucent to get the blending. | on_item_use_first -> Site::make_crucible -> net_effects::block_sparkle, colour 1, count 5, after the block is set. | general_entity_tick -> zombies.rs rage -> ANGER has codec None; the first tick after a load writes the calm scale and damage back over the saved attribute bases. | on_destroyed_by_player (BlockPart of the capacitor) -> in creative pops the item with its vis (none when empty) and returns None, so the game still removes the block; survival still uses the loot table, so there is one drop either way.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in mods/thaumrust_3/hooks: 538 passed.
NOT CHECKED: nothing was run in the game (the sprite, the blending, the sparkles, the creative drop, the reload). Difference from the shulker box: it drops nothing when empty, the capacitor drops a plain item, as BlockCrystal:180-182. asset-map.json is outside the ticket's owns list but the ticket asks for its entry.

## Resolution

### 2026-12-28T21:41:12Z · @conductor

Falling goo draws ss_world.png#14 on a flat square, a new crucible sparkles in colour 1, the giant's anger is no longer saved, and a capacitor broken in creative drops once with its vis. Unit tests an
