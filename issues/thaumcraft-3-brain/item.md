---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-brain-jar
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded-3', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Brain in a jar: eats xp

Pulls and eats xp orbs to 1000, gives a random part back on right-click, drops the rest when broken, saving and sync. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: brain_in_a_jar
Read first: spec Brain in a Jar block entity
Java: TileJarBrain:32-56, TileJarBrain:112-150, BlockJar:51-87, BlockJar:136-155
Files: mods/thaumrust_3/src/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs

## Comments

### 2026-12-28T14:31:34Z · @domain-builder

[domain-builder] done: The brain in a jar draws in and eats xp orbs up to 1000, gives 0 to 63 back per click, drops the rest however it is removed, saves and syncs XP. Compiled, unit tested and wired in; no scenario has been played.
Files: mods/thaumrust_3/src/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test mods/thaumrust_3 pass (679, 11 of them for brain_jar); clippy -D warnings on the domain crate pass; cargo test mods/thaumrust_3/hooks pass (211); make contract-check OWNER=domain-builder clean. Clippy -D warnings on the hooks crate fails on unused code in other tickets' files (aspect_table, thaumonomicon_map, crucible and others), none in brain_jar.rs. NOT PLAYED: all 17 scenarios wait for step 8. To watch there: that set_velocity moves xp orbs, that right_click_block cancelled on the client with Success still sends the click (magic_mirror relies on the same), and that block_entity_data_received comes with a chunk load. HOW: clicks are queued for the jar's own tick, so XP changes up to one tick after the click. Dropped xp comes from block_changed_by (its old_block_entity), because PreRemoveSideEffectsEvent has no dimension; xp is awarded in level_tick_post. Orbs are made by LevelRef::award_experience, which may merge them; all of their Value x Count is eaten. DIFFERENCES: the original also pulls on the client, here only the server does; the pause between sighs counts ticks instead of the clock; spectators are not looked at. Wiring in lib.rs: level_tick_post, server_stopped, block_changed_by, right_click_block. DEFERRED: drawing (another file). CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:31:34Z · @conductor

The brain in a jar draws in and eats xp orbs up to 1000, gives 0 to 63 back per click, drops the rest however it is removed, saves and syncs XP. Compiled, unit tested and wired in; no scenario has bee
