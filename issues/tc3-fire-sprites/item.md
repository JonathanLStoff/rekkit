---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the Wand of Fire draws the game's flame and lava sprites

The original's Wand of Fire stream (FXScorch) draws the game's flame and lava particle sprites. Our draw code can only sample the block and item atlases, so until now it shows orange embers.

1. Add `mods/thaumrust_3/content/assets/minecraft/atlases/blocks.json` with two `single` sources: `minecraft:particle/flame` and `minecraft:particle/lava` (`scripts/pack_mod.py` accepts atlas files now).
2. In the hook code that draws the Wand of Fire (`wand_draw` under `mods/thaumrust_3/hooks/src`), use those two sprites in place of the embers, as `FXScorch` does (`make java-show DIR=assets/decompiled/Thaumcraft MEMBER=FXScorch#<method>`): which sprite when, size, colour, fading.

You own both paths for this ticket. Acceptance: `make check-mods MOD=thaumrust_3` accepts the atlas file, `cargo test --locked` in `mods/thaumrust_3/hooks` passes.

## Comments

### 2026-12-28T18:46:33Z · @hook-engineer

[hook-engineer] done: The Wand of Fire's stream draws the game's flame and lava particle sprites, added to the block atlas; the orange ember stand-in is removed. Not looked at in a running game.
Files: mods/thaumrust_3/content/assets/minecraft/atlases/blocks.json, mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs
STATUS: done
HOOKS: register_render_pipelines -> wand_draw::pipelines -> one optional pipeline per sprite (minecraft:particle/flame, minecraft:particle/lava); client_setup and client_resources_reloaded -> wand_draw::resources_loaded -> finds them, warns if a sprite is missing; submit_custom_geometry -> wand_draw::draw -> draws the scorches with them.
The pipelines and the FXScorch look were already in wand_draw.rs, waiting for the atlas file. Compared with FXScorch: sprite 48 or 49 (flame or lava) with equal chance; half size 0.1 * (2.0 to 2.5) * (age/50 + 0.25) * 2; red and green = min(age * 9 / 50, 1), blue 1; alpha 1, so it does not fade out but ends at age 50. These already matched and are unchanged.
Changed: removed the ember fallback. If a sprite is ever missing from the atlas, its scorches are not drawn and the log has a warning.
NOT CHECKED: how it looks in the game. The checks do not prove that the engine stitches the two sprites into the block atlas; the log warning 'the flame and lava sprites are not in the block atlas' would show that it does not.
git does not track wand_draw.rs yet, so git diff shows nothing for it.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; cargo test --locked in hooks pass (505); make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-28T18:46:33Z · @conductor

The Wand of Fire's stream draws the game's flame and lava particle sprites, added to the block atlas; the orange ember stand-in is removed. Not looked at in a running game.
