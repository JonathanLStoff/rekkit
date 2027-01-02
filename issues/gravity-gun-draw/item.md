---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:blocks-look
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contract', '@gravity-gun-contract-2', '@gravity-gun-block-2', '@gravity-gun-settings']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Draw the block in flight

block_look.rs: the render-state modifier that hands the synced block state of a gravrust_gun:block entity to the renderer, and the renderer that draws it, both as 'Block in flight look on Horizon' says; lib.rs gets the module and its two client registrations. flying_block.rs already declares the synced state and its read for the client: change it only if that read cannot be called with `&dyn ClientHost`. mods/rusty_nether_ores/hooks/src/hellfish.rs shows a registered renderer. The original's shadow is left out (Horizon gap, already reported). Done: the hooks crate builds; unit tests for state to Tag and back (a block without properties, a chest, a slab) and for the offset, which puts the cube's middle 0.4625 above the feet; the block_look scenarios pass once entities-pick-up and the keys (the `other` part) are in, and their screenshots show the blocks.

Size: ~90k tokens.
Covers: block_look
Read first: spec Block in flight look, Block in flight look on Horizon
Java: RenderBlock#renderBlock
Files: mods/gravrust_gun/hooks/src/block_look.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T17:04:45Z · @conductor

Screenshots asked for by this ticket are taken in step 8 by the live run, not here: this worktree has no built game yet. Finish everything else, list the screenshot under notes, and report done.

### 2026-12-28T18:08:35Z · @hook-engineer

[hook-engineer] done: A gravrust_gun:block entity is drawn as the block it carries, in its state, full size and centred. Builds and unit tests pass; the block_look scenarios have not been played in the game.
Files: mods/gravrust_gun/hooks/src/block_look.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done
HOOKS: register_entity_render_state_modifiers -> Carried: reads the synced block state (flying_block::carried_state) and puts it in the render state's values under gravrust_gun:block; register_entity_renderers -> Look: translates by [-0.5, -0.0375, -0.5] and draws the block with its properties. No value yet: draws nothing. Unknown block, unreadable state or a refused draw: Err with the block's name.
DIFFERENCE FROM THE OUTLINE: BlockEntityDrawContext::block takes a BlockKey, not a name, and only a host resolves one. The modifier therefore resolves it each frame into a static name -> key map (KEYS) that the renderer reads. flying_block.rs is unchanged: carried_state already takes &dyn ClientHost.
NOT VERIFIED: the 9 block_look scenarios and their screenshots; they need the game (the conductor's), entities-pick-up and the keys. In particular nothing here has shown that the synced state reaches the modifier in the running game.
GAPS: none new (the shadow is already reported)
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks crate 42 unit tests pass (5 new), clippy -D warnings clean

## Resolution

### 2026-12-28T18:08:36Z · @conductor

A gravrust_gun:block entity is drawn as the block it carries, in its state, full size and centred. Builds and unit tests pass; the block_look scenarios have not been played in the game.
