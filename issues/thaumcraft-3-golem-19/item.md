---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-golem-placer
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-7', '@thaumcraft-3-contract-8', '@thaumcraft-3-golem-10', '@thaumcraft-3-golem-15', '@thaumcraft-3-golem-16', '@thaumcraft-3-golem-18', '@thaumcraft-3-golem-4', '@thaumcraft-3-golem-7', '@thaumcraft-3-golem-8', '@thaumcraft-3-golem-9', '@thaumcraft-3-iron-4', '@thaumcraft-3-item-92', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem placers

Tooltip, where each kind may be placed with its messages, and the call to spawn_golem with core, accessories, side and owner. An inventory is anything with an item container on it. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): golem placer items must call golems::body::spawn_golem (thaumcraft-3-golem-24). The core's overlay: the item model selects on custom_data being exactly {core: n}, so a stack with core and deco shows none (ItemGolemPlacer:22-34 draws it): register a select property for the item model (`thaumrust_3:golem_core`) and use it in the models of the placers; write a stack without accessories as {core: n} with no empty deco. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: wood_golem_worker, clay_golem_worker, advanced_clay_golem_worker, stone_golem_worker, advanced_stone_golem_worker, tallow_golem_worker, straw_golem_worker, iron_golem_guardian
Read first: spec Golem placers
Java: ItemGolemPlacer:64-149, ItemGolemPlacer:162-207
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs

## Comments

### 2026-12-28T06:03:18Z · @hook-engineer

[hook-engineer] done: The eight golem placers place their golem (core, accessories, side, owner), refuse with the original's messages, are used up outside creative, show their tooltip, and draw the core overlay through the model property thaumrust_3:golem_core. Compiled and unit-tested; no scenario was played.
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/items/wood_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/clay_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/stone_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/tallow_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/straw_golem_worker.json, mods/thaumrust_3/content/assets/thaumrust_3/items/iron_golem_guardian.json, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart::on_item_use_first (server) -> use_items.rs place -> checks the block, calls golems::body::spawn_golem, uses one up; a refusal tells the player and lets the block's own use follow, as the original does. ItemPart::use_on (both sides) -> Fail, so that the off hand is not used after it. ItemPart::tooltip -> core in grey, accessories in dark green. Hooks::register_select_item_model_property and item_model_select_property (lib.rs) -> thaumrust_3:golem_core, the core's number whatever the accessories.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; hooks crate tests 143 passed, 6 of them new here; clippy has one warning in use_items.rs: placer_data is not called yet (first follow_up). make contract-check is not clean for these items: the two findings are in the follow_ups and are other roles' files. The overlay, tooltip and placing were not seen in the game.
Choices: an inventory is a block with the engine's item capability (asked without a side and at the clicked side); blast furnace and smoker count as furnaces; every block in minecraft:wooden_fences counts as the original's fence (lift only on top), the nether brick fence lifts on every side as in ItemGolemPlacer:140.

## Resolution

### 2026-12-28T06:03:18Z · @conductor

The eight golem placers place their golem (core, accessories, side, owner), refuse with the original's messages, are used up outside creative, show their tooltip, and draw the core overlay through the
