---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-tool-sword
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-elemental', '@thaumcraft-3-elemental-2', '@thaumcraft-3-golem-4', '@thaumcraft-3-hoe', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Sword of the Zephyr

Sweeping full attacks through the engine's own player attack, not a copy, sparing own golems and pets; the held wind that pushes and slows falling. Do not let the sweep call itself. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): the Sword of the Zephyr calls particle_block::smoke_spiral (thaumcraft-3-sword-2); decide how the Sword of the Zephyr detects held right-click (thaumcraft-3-decide-16). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: sword_of_the_zephyr
Read first: spec Sword of the Zephyr
Java: ItemElementalSword:37-102
Files: mods/thaumrust_3/hooks/src/glue/items/tools.rs

## Comments

### 2026-12-28T17:01:49Z · @hook-engineer

[hook-engineer] done: Sword of the Zephyr written and wired: sweep through the engine's own attack (own golems and pets spared), held wind that pushes, slows a fall, wears, sounds and smokes. Compiled and unit tested; no scenario played.
Files: mods/thaumrust_3/src/items/zephyr_sword.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: on_left_click_entity (part) -> tools.rs sweep -> PlayerRef::attack on every living thing within 1.1 blocks, each with the charge of the blow itself, guarded by a flag against sweeping itself. level_tick_post -> tools::tick -> runs the sweeps the engine refused as Busy inside the blow; from the engine's source this is the normal way, single player included, so the neighbours are hit just after the target, not before it as in the original. sweep_attack -> tools::sweeps -> turns the game's own sword sweep off for this sword (it would hit own golems). use_duration + use_animation_v2 (Block) -> held right-click (decide-16: no component in the item JSON needed). on_use_tick (server) -> push, fall distance / 1.2, 1 wear and wind sound at 0, 20, 40.. client_tick_post -> tools::client_tick -> the player's fall speed / 1.2, particle_block::smoke_spiral and the puff on the ground. server_stopped -> tools::stopped.
GAPS: see the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; clippy has no warning in my files; 8 new unit tests pass. make contract-check fails with 118 problems of the mod, none naming this sword. cargo test of the hooks crate: 376 pass, 1 fails in worldgen/hilltop.rs, not mine (follow_up).
NOT VERIFIED: nothing was played in the game. To watch in step 8: that the queued sweep runs in level_tick_post, the wear of 2 for two hits, the slowed fall, the smoke. Anvil repair is the item JSON's and Repair the vis_repair code's; neither was touched or tested here.

## Resolution

### 2026-12-28T17:01:49Z · @conductor

Sword of the Zephyr written and wired: sweep through the engine's own attack (own golems and pets spared), held wind that pushes, slows a fall, wears, sounds and smokes. Compiled and unit tested; no s
