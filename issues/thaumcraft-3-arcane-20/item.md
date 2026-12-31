---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-ear
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-17', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane ear

Note and instrument, right-click, listening for note blocks through the engine sound or block hooks, 10 ticks of redstone, saving. If no hook tells of a note block playing, report it as a horizon gap. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): arcane_levitator.rs and arcane_ear.rs must set the 'powered' block state (thaumcraft-3-arcane-40).

Size: ~130k tokens.
Covers: arcane_ear, wooden_devices
Read first: spec Arcane Ear block entity
Java: TileSensor:34-60, TileSensor:89-139, BlockWoodenDevice:394-419, BlockWoodenDevice:517-539
Files: mods/thaumrust_3/src/arcane_ear.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_ear.rs

## Comments

### 2026-12-28T07:41:06Z · @domain-builder

[domain-builder] done: Arcane ear written and wired: click raises the note, hears note blocks within 64 blocks through note_block_play, 10 ticks of redstone in the powered state, note and tone saved. Unit tests and contract-check pass; no scenario has been played.
Files: mods/thaumrust_3/src/arcane_ear.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_ear.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test mods/thaumrust_3 pass (573, 7 of the ear); cargo clippy -D warnings mods/thaumrust_3 pass; hooks crate tests pass (196, 1 of the ear); make contract-check OWNER=domain-builder clean. Clippy with -D warnings on the hooks crate fails on code nothing calls yet in other modules (research.rs, smelting_bonus.rs, aspect_icon.rs, particle_bore.rs and more); clippy shows nothing for arcane_ear.rs. Not played: the 14 ear scenarios wait for step 8.
HOW: note_block_play (block events, before the block entity ticks of the same level tick) and neighbor_changed only queue; the ear's tick acts; level_tick_post clears the notes. Clicks are queued too, because replace_data empties the unsaved redstone count. The powered block state is set, which settles the ear's half of thaumcraft-3-arcane-40.
CHOICES: (1) As in the Java, the instrument it listens for is set only when a neighbour changes, so an ear just placed on stone listens for the harp until then, while a click already plays the drum. (2) As in the Java (block event with instrument -1), an ear that hears its note plays it as a harp if there is air above. (3) The six neighbours' neighbours are updated as well, because the contract wants a bulb behind a block to light; the Java updated only the ear's and the lower block's neighbours.
UNCERTAIN: the table of instruments by block (tone_below) was written from knowledge of the game and its tags, not checked against the game's data, which is not on this machine. The contract's stone, sand, glass, wood and dirt are plain cases; rarer blocks (copper variants, metals, other mods' blocks) may be wrong, which makes an ear on them deaf.
DEFERRED: the levitator attribute and scenarios of wooden_devices belong to arcane_levitator.rs, another ticket.
CORE-NEEDS: none

## Resolution

### 2026-12-28T07:41:06Z · @conductor

Arcane ear written and wired: click raises the note, hears note blocks within 64 blocks through note_block_play, 10 ticks of redstone in the powered state, note and tone saved. Unit tests and contract
