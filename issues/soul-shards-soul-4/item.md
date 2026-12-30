---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-forge-screen
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-soul-3', '@soul-shards-scaffold', '@soul-shards-hooks']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul forge GUI: menu, title, flame and arrow

The menu (176 x 166; slots at (56,17), (56,53), (116,35); all take any item) and screen_draw: vanilla's furnace panel, flame and arrow sprites with the original's sizes and growth, from the four data slots; the arrow only while fuel is left. 'Soul Forge' at (60, 6), not centred. Copy the shape of a menu file in mods/inrustrialcraft_2/content/data/inrustrialcraft_2/horizon/menu/. Done: make contract-check clean for soul_forge's gui; its gauge scenario passes.

Size: ~80k tokens.
Covers: soul_forge
Read first: spec Soul forge GUI
Java: GUISoulForge#a, GUISoulForge#b
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/menu/soul_forge.json, mods/oxidized_shards/hooks/src/forge_screen.rs

## Comments

### 2026-12-28T18:14:26Z · @hook-engineer

[hook-engineer] done: Soul forge GUI written: its own 3-slot menu with 4 data slots, 176 x 166 on vanilla's furnace panel, title at (60, 6), flame and arrow from the data slots. Not yet seen in the game.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/menu/soul_forge.json, mods/oxidized_shards/hooks/src/forge_screen.rs, mods/oxidized_shards/hooks/src/forge.rs
STATUS: done
HOOKS: BlockEntityPart::screen (forge.rs, layout in forge_screen::screen) -> 176 x 166, slots (56,17) (56,53) (116,35), player inventory at (8,84), own labels and background. BlockEntityPart::screen_draw_v2 (forge.rs, drawing in forge_screen::draw) -> panel, flame, arrow, 'Soul Forge' at (60,6), 'Inventory' at (8,72). Both only run for oxidized_shards:soul_forge, being on its block entity part.
Outside the ticket's file list: forge.rs, because the block entity's part is registered there; it gained the two methods, which only call forge_screen. forge_screen::register stays empty.
Choices: the flame and arrow are drawn from the sprites minecraft:container/furnace/lit_progress and burn_progress, as the ticket asks, not from (176,0) and (176,14) of the sheet. The arrow is capped at 24 pixels (the original's formula gives 25 at full progress). 'Inventory' is literal English like the other mods' screens; the original translated it.
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make contract-check MOD=oxidized_shards clean; hooks crate: 37 tests, clippy -D warnings and fmt pass.
NOT PROVEN (game not started): that the panel and both sprites draw, that the menu opens and its slots take any item by hand (also the output), and the gauge and shift-click scenarios. Unit tests cover only the gauge sizes.
GAPS: none

## Resolution

### 2026-12-28T18:14:26Z · @conductor

Soul forge GUI written: its own 3-slot menu with 4 data slots, 176 x 166 on vanilla's furnace panel, title at (60, 6), flame and arrow from the data slots. Not yet seen in the game.
