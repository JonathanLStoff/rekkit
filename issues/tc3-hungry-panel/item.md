---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the hungry chest's window has no background

# thaumrust_3: the hungry chest's window has no background

Seen in the game (2026-12-29): the window shows the title, the label and the items, but no panel and no slots behind them.

Cause: `screen_draw_v2` in `hooks/src/glue/blocks/hungry_chest.rs` draws `minecraft:textures/gui/container/generic_54.png`. `draw.sprite` takes the name in the GUI atlas, without `textures/` and `.png` (as the mod's own pictures: `thaumrust_3:gui/guiresearchtable`): `minecraft:gui/container/generic_54`. For an unknown name it returns false and draws nothing.

Wanted: the right name; and where the mod draws a window's background, a false from `draw.sprite` is logged once instead of ignored, if a shared helper makes that small. A unit test that no picture name in the glue holds `textures/` or `.png` where it is handed to `draw.sprite` (or the test drives `screen_draw_v2` with a recording DrawContext and checks the names).
Check every other name the mod hands to `draw.sprite`, `sprite_quad` and the like the same way, and that each of its own pictures exists under `content/assets/thaumrust_3/textures/`.

Acceptance: `make agent-gate MOD=thaumrust_3` passes; the conductor looks at the window in the game.

owns: mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/tests/

## Comments

### 2026-12-29T06:09:10Z · @hook-engineer

[hook-engineer] done: The hungry chest's window draws its background under the right atlas name (minecraft:gui/container/generic_54); a missing picture is logged once; tests check every picture name in the mod's code. Not yet looked at in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/tests/picture_names.rs
STATUS: done
HOOKS: BlockEntityPart::screen_draw_v2 -> hungry_chest.rs panel() -> draws the window's background from the vanilla picture, logs once if draw.sprite answers false.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.
Other names: the chest's was the only wrong one. Read against the engine's HudAtlas::gui_lookup, minecraft:toast/advancement (research popup) and block/lava_still (thaumonomicon, which also has a fluid fallback) have the right form. Every literal thaumrust_3:gui/ name has its png (new test); the aspect icons' built names were already tested. The mod does not use sprite_quad on a DrawContext.
The scan reads string literals, so a name built with format! is not covered by it.
The logging is only in the hungry chest: the other windows' files are not owned by this ticket (follow_up).
The conductor still has to look at the window in the game.

## Resolution

### 2026-12-29T06:09:10Z · @conductor

The hungry chest's window draws its background under the right atlas name (minecraft:gui/container/generic_54); a missing picture is logged once; tests check every picture name in the mod's code. Not
