---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-furnace
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infernal-3', '@thaumcraft-3-aura-8', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-smelting']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infernal furnace: smelting

The centre block entity: 32 stacks fed by falling items, one smelt per 80 - 20 x bellows ticks for 1 vis, results, bonus nuggets and xp out of the front, flux, burning, saving. Building and breaking the structure is the multiblock part. Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): smoke above the infernal furnace's heart (thaumcraft-3-smoke). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~160k tokens.
Covers: infernal_furnace
Read first: spec Infernal Furnace block entity, Infernal furnace
Java: TileArcaneFurnace:95-210, TileArcaneFurnace#ejectItem, BlockArcaneFurnace:65-97
Files: mods/thaumrust_3/src/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs

## Comments

### 2026-12-28T06:30:27Z · @domain-builder-pro

[domain-builder-pro] done: The infernal furnace's heart takes falling items into 32 slots, smelts one per 80 - 20 x bellows ticks for 1 vis, throws results, bonus nuggets and xp out by the bars, gives flux, burns creatures, saves, and smokes. Unit tests pass; nothing was played in the game yet.
Files: mods/thaumrust_3/src/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (387, 14 of them new). cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings: pass. cargo test on the hooks crate: pass (173, 2 of them new). cargo clippy on the hooks crate with -D warnings FAILS, only on unused functions in other tickets' files (glue/aspect_table.rs, aura.rs, blocks/alembic.rs, blocks/crucible.rs and maybe more: I read the first 90 lines); without -D warnings it names nothing in infernal_furnace.rs. make contract-check: one line for infernal_furnace, a content one (see follow_ups). No scenario was played.
HOW IT WORKS: the block entity's own tick looks for entities in the lava's cell; entity_inside has no ServerHost. All 27 cells are the same block, so each has a block entity that ticks, but only part 0 does anything. The slots are a ModContainer with no open face, plus block_container_keeps_contents, so that hoppers get no slot and what it held is lost when broken; both follow the engine's documentation, not a test in play. lib.rs has one new line, in block_animate_tick, for the smoke.
FROM THE ENGINE'S SOURCE: EntityRef fire_immune and fire_ticks, RecipeMatch.experience, and that summon reads Value and Motion of an experience orb. Added to blocks.md and entities.md.
DEFERRED / DIFFERENT FROM THE JAVA: (1) The sparks of a smelt appear in the bars, but do not fly outwards as ClientProxy#furnaceLavaFx makes them. (2) TileArcaneFurnace#g:101-107 shortens the running item after a reload if bellows were added while it cooked; here that item keeps its time and the bellows count from the next. (3) Stacks merge only if their data is the same too; the original compares item and damage only and would lose the data. (4) The tiny push to the middle (0.0001 a tick) is given to items only, not to creatures. (5) Fire Protection does not shorten the 10 seconds.
UNCHECKED: whether entities_in leaves out players in spectator mode; if not, one in the lava would be set on fire.
CORE-NEEDS: none

## Resolution

### 2026-12-28T06:30:27Z · @conductor

The infernal furnace's heart takes falling items into 32 slots, smelts one per 80 - 20 x bellows ticks for 1 vis, throws results, bonus nuggets and xp out by the bars, gives flux, burns creatures, sav
