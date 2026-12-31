---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-tool-shovel
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-elemental', '@thaumcraft-3-elemental-2', '@thaumcraft-3-magic-6', '@thaumcraft-3-pickaxe', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Shovel of the Earthmover

The 3x3 digging with following drops and the 3x3 laying from the inventory, wear a block. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): the Axe of the Stream and the Shovel of the Earthmover must call spawn_following_item (thaumcraft-3-axe-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: shovel_of_the_earthmover
Read first: spec Shovel of the Earthmover
Java: ItemElementalShovel:38-124
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs

## Comments

### 2026-12-28T16:47:35Z · @hook-engineer

[hook-engineer] done: The Shovel of the Earthmover digs the flat 3x3 with drops that fly to the player and lays a 3x3 from the inventory. Compiled and unit tested, not played.
Files: mods/thaumrust_3/src/items/earthmover.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: break_block (through the existing tools::breaks line in lib.rs) -> digs -> not sneaking, the 8 others in #minecraft:mineable/shovel go for 1 wear each, drops by spawn_following_item type 3, fortune counts and silk touch does not, no drops in creative. ItemPart::damage_item -> cancels the wear of the struck block in the same tick (it breaks as any block). ItemPart::use_on -> lay -> the 3x3 against the clicked face, 1 item and 1 wear each, dirt for grass, sound and sparkles.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; hooks clippy --all-targets has nothing for tools.rs; 8 unit tests in earthmover.rs pass. contract-check still fails for the mod (118 problems when run), none of them names the shovel.
NOT PLAYED: no scenario was run. Unproven until step 8: that the engine asks damage_item for the struck block's wear in the same tick as break_block (scenarios expect 107, a failure would read 108), and the arm swing from SuccessServer.
CHOICES: the original matched item damage with block metadata, so only a block in its default state is laid (no turned logs, double slabs, doors or beds); computed properties (snowy, distance, waterlogged, fence sides) are ignored. Differences from the original: a stack with minecraft:container contents is never used up, places the player may not change (may_interact, may_build) are skipped, and a block that cannot stay there is not laid.
The anvil repair is in the item JSON and Repair in vis_repair, both from other tickets; I did not change them.

## Resolution

### 2026-12-28T16:47:35Z · @conductor

The Shovel of the Earthmover digs the flat 3x3 with drops that fly to the player and lays a 3x3 from the inventory. Compiled and unit tested, not played.
