---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-excavation
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-enchantments-3', '@thaumcraft-3-wand-3', '@thaumcraft-3-world', '@thaumcraft-3-world-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wand of Excavation

Digging while held, by the spec's speeds, with progress reset, drops, Wand Fortune, the rumble and wear on release. Progress is kept per player. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call casting_wand::spend from what a wand pays for (thaumcraft-3-call-15). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: wand_of_excavation
Read first: spec Wand of Excavation
Java: ItemWandExcavation:91-174, ItemWandExcavation:207-218, Utils:773-790
Files: mods/thaumrust_3/hooks/src/glue/items/world_wands.rs

## Comments

### 2026-12-28T16:58:28Z · @hook-engineer

[hook-engineer] done: The Wand of Excavation digs while held by the original's rules (progress, drops with Wand Fortune, rumble, wear). It compiles and its unit tests pass; it has not been played in the game.
Files: mods/thaumrust_3/src/items/excavation.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart on wand_of_excavation. use_duration -> 50 ticks; use_animation_v2 -> bow; on_use_tick (server) -> look line of 10 blocks, rumble, progress, break with drops, ends the pull once more is dug than uses are left; on_stop_using (server) -> charges the wear and forgets the progress when let go, keeps both when the pull ran its 50 ticks (charged at the next pull). Charging, Frugal and the re-equip bob were already there in attack_wands.rs.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; make contract-check names nothing of wand_of_excavation; 8 unit tests in items::excavation pass; clippy names nothing in these files. None of the 26 scenarios was played.
UNIT TESTS: the rumble interval, the count kept per player and the wear of a full pull charged at the next one, as the contract's notes ask; also the speeds, the sum needed and the 52 ticks of obsidian. The rumble's sound id and volume are the bore's constants and have no test of their own.
CHOICES: (1) The game has no materials, so 'stone' is mineable/pickaxe less a list of metal and other blocks, and 'grass, dirt, sand' is mineable/shovel less clay and snow. (2) Blocks the player may not change (spawn protection, adventure mode) count as unbreakable, as with the trade wand; the original did not check. (3) Choosing another slot ends the pull and wears the wand in its old slot, as the attack wands do; if the wand is no longer there, the next pull is charged.
casting_wand::spend (thaumcraft-3-call-15): not called, since this wand costs no vis to use; Charging takes it from the aura.
The beam and the crack stages are left to thaumcraft-3-wand-2. The progress (Digs) is kept on the server only, so that ticket must count it on the client or be sent it; the rules in items/excavation.rs can run on either side.

## Resolution

### 2026-12-28T16:58:28Z · @conductor

The Wand of Excavation digs while held by the original's rules (progress, drops with Wand Fortune, rumble, wear). It compiles and its unit tests pass; it has not been played in the game.
