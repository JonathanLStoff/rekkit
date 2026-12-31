---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-tool-axe
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-elemental', '@thaumcraft-3-elemental-2', '@thaumcraft-3-elemental-3', '@thaumcraft-3-item-92', '@thaumcraft-3-magic-6', '@thaumcraft-3-messages-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Axe of the Stream

The farthest connected log on breaking and on right-click, following drops, wear, effects. Logs by the block tag. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: axe_of_the_stream
Read first: spec Axe of the Stream
Java: ItemElementalAxe:52-147
Files: mods/thaumrust_3/src/items/connected_logs.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs

## Comments

### 2026-12-28T06:16:29Z · @hook-engineer

[hook-engineer] done: The Axe of the Stream takes the farthest connected log on breaking and on right-click, sends its drops to the player, wears 1 (2 and 1 in turn on right-click), and bubbles at both ends. Compiled and unit-tested; no scenario has been played yet.
Files: mods/thaumrust_3/src/items/connected_logs.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: Hooks::break_block -> glue::items::tools::breaks -> cancels the break of a log (not sneaking), takes the farthest one instead, 1 wear. ItemPart::use_on -> tools::Stream -> the same on right-click, main hand only, 2 then 1 wear in turn (one switch for all axes, as in the original); it answers on both sides, which is meant to stop the log being stripped.
How: LevelRef::destroy_block with collect rolls the drops with the axe (Fortune, Silk Touch) and hands them to spawn_following_item, trail 10; no drops in creative. Sneaking answers nothing, so the axe is an ordinary one and also strips.
Kinds: every minecraft: block in #minecraft:logs is one kind, except stems and hyphae of the Nether, which go only with themselves; every other log (greatwood, silverwood, other mods') too. Stripped logs and wood count with the overworld logs: my reading, the original had none.
Tests: 6 unit tests in connected_logs.rs pass (far end, corners and gap, ties, the 1024 cap, kinds, wear in turn). Neither contract's notes asks for a further one.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; hook crate clippy shows nothing for tools.rs. make contract-check MOD=thaumrust_3 fails with 401 problems in the mod, one of them on this item (its icon, see follow_ups).
Not played: all 13 scenarios. The 2 anvil ones rest on the item JSON (minecraft:repairable), which was there already. The 2 Repair ones (level 4) need the existing ticket 'Repair: gear mends with vis'; nothing for Repair was written here.
Engine reference: two lines added to items.md under Mining.

## Resolution

### 2026-12-28T06:16:29Z · @conductor

The Axe of the Stream takes the farthest connected log on breaking and on right-click, sends its drops to the player, wears 1 (2 and 1 in turn on right-click), and bubbles at both ends. Compiled and u
