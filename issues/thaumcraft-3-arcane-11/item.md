---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-bellows
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-pressure-3', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane bellows

Placement toward the block served, the vanilla furnace speed-up, the pumping state for its renderer, saving. Crucible and infernal furnace count bellows themselves. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: arcane_bellows, wooden_devices
Read first: spec Arcane Bellows block entity
Java: TileBellows:18-68, BlockWoodenDevice:213-247, BlockWoodenDevice:302-309
Files: mods/thaumrust_3/src/bellows.rs, mods/thaumrust_3/hooks/src/glue/blocks/bellows.rs

## Comments

### 2026-12-28T05:31:15Z · @domain-builder

[domain-builder] done: Arcane bellows: placing and turning toward what they serve, falling off, the vanilla furnace push, the client pump with its wheeze, and saving. Unit tests, clippy and contract-check pass; no scenario has been played yet.
Files: mods/thaumrust_3/src/bellows.rs, mods/thaumrust_3/hooks/src/glue/blocks/bellows.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test (303 + 1 pass, 11 of them for the bellows), cargo clippy --all-targets -D warnings clean, contract-check clean for domain-builder; clippy on the hooks crate builds with nothing reported for bellows.rs or lib.rs. NOT RUN: the contract scenarios (step 8). Only the game can confirm: merge_data on a running furnace, the tick delay kept in the block entity's unsaved `data` between ticks, use_block = False on the furnace click. HOW: right_click_block (new method in lib.rs, both sides) refuses a click where they cannot go and keeps the furnace shut where they can; state_for_placement and on_place turn them north, south, west, east; update_shape drops them; the block entity saves onVanillaFurnace and the state's facing is the orientation. FOR THE RENDERER: glue::blocks::bellows::PUMPS.inflation(&pos). As in the original, onVanillaFurnace is fixed when placed (here on the first tick), so a crucible replaced by a furnace is not hurried. Blast furnaces and smokers are not served: the original knows only the furnace. DEFERRED: nothing of the bellows; the levitator scenarios under wooden_devices belong to arcane_levitator, whose glue was still empty when I read it. CORE-NEEDS: none.

## Resolution

### 2026-12-28T05:31:15Z · @conductor

Arcane bellows: placing and turning toward what they serve, falling off, the vanilla furnace push, the client pump with its wheeze, and saving. Unit tests, clippy and contract-check pass; no scenario
