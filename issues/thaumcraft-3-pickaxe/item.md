---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-tool-pickaxe
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-9', '@thaumcraft-3-aura-8', '@thaumcraft-3-axe', '@thaumcraft-3-elemental', '@thaumcraft-3-elemental-2', '@thaumcraft-3-native-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Pickaxe of the Core

Native clusters by ore block tag and Fortune, the look through 8 blocks for the strongest aspect with its picture on the face, fire on hit. Aspects come from the aspect system. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: pickaxe_of_the_core
Read first: spec Pickaxe of the Core, Nuggets, clusters and food
Java: ItemElementalPickaxe:42-169, Utils#findSpecialMiningResult
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs

## Comments

### 2026-12-28T16:40:11Z · @hook-engineer

[hook-engineer] done: Pickaxe of the Core: native clusters by ore block and Fortune, the strongest aspect behind a face, fire on hit, 5 wear a look. Compiled and unit-tested; not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/src/items/core_pickaxe.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/src/net.rs, mods/thaumrust_3/hooks/src/glue/net.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: global break_block (line in lib.rs was there) -> tools::breaks -> mines: a metal ore, not sneaking, not creative, goes with its loot; each stack becomes a cluster with chance 0.275 + 0.075 a Fortune level, same count, orb ping, no wear. ItemPart::use_on -> server: rolls the drops of the 3x3x8 column with an empty hand, sends the strongest aspect (new message CoreAspect, id 112) to the one who clicked, 5 wear, wand sound; client: sparkles, and worn_draw::found shows the icon. ItemPart::on_left_click_entity -> 40 ticks of fire, players only where can_harm says so.
GAPS: none.
CHECK: make check-mods pass; make agent-gate pass; contract-check names nothing for pickaxe_of_the_core (its remaining problems are other blocks and items). Unit tests passed: 951 in the mod crate, 353 in hooks; after that run only the import order of tools.rs was changed by rustfmt. Later hook builds failed at times on other tickets' files being edited, with no error in a file of this ticket.
NOT PLAYED: none of the 14 scenarios. The anvil ones rest on the item JSON (minecraft:repairable), which was there; the 2 Repair ones (level 4) belong to thaumcraft-3-repair.
DECISIONS: (1) The ore is known by its block id and block tags through cluster_of, so nether gold ore gives no cluster. (2) Silk Touch does not stop clusters, as the Java has no such check; the arcane bore does check it. (3) Every stack an ore drops can become a cluster; the original loses other drops of such an ore, here they stay or turn. (4) The original's client rolls the drops for the look; here the server does, as a client has no loot tables.

## Resolution

### 2026-12-28T16:40:11Z · @conductor

Pickaxe of the Core: native clusters by ore block and Fortune, the strongest aspect behind a face, fire on hit, 5 wear a look. Compiled and unit-tested; not played in the game.
