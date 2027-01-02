---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-levitator
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-17', '@thaumcraft-3-aura-8', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane levitator

Ranges with stacking, lift and cushion, no fall damage, redstone, vis, sparkles. Players move by their own client, so their speed must be set there too. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): arcane_levitator.rs and arcane_ear.rs must set the 'powered' block state (thaumcraft-3-arcane-40).

Size: ~130k tokens.
Covers: arcane_levitator, wooden_devices
Read first: spec Arcane Levitator block entity, Devices
Java: TileLifter:19-88, BlockLifter:37-91
Files: mods/thaumrust_3/src/arcane_levitator.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_levitator.rs

## Comments

### 2026-12-28T07:39:14Z · @domain-builder

[domain-builder] done: Arcane levitator: range with stacking, lift, cushion, no fall damage, redstone with the 'powered' state, vis and sparkles; players are moved by their own client. Compiled and unit-tested, no scenario played yet.
Files: mods/thaumrust_3/src/arcane_levitator.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_levitator.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. TEST: cargo test on mods/thaumrust_3 pass (8 new for the levitator), its clippy clean, hooks tests pass (1 new), contract-check clean for domain-builder. Clippy on the hooks crate with -D warnings fails only on functions of other files that nobody calls yet; none in the levitator's. NOT PLAYED: none of the 22 scenarios was run; what most needs play is the client's player movement (range sent by block_entity_update_tag, speed set in block_entity_client_tick) and setting 'powered' from the block entity's own tick. HOW: the server tick reads the redstone and the stack live each tick and measures the range again when the count of unpowered neighbours changes or after 200 ticks, instead of the original's flags on the neighbours. The range is synced to clients, not saved. Players get PlayerRef::hold_up on the server (no fall, no kick for flying). Bats are not carried (from memory of 1.4.7's canBePushed, not checked in the Java); armour stands are left out as our choice, 1.4.7 has none. wooden_devices asks for unit tests of sounds: the levitator makes none. DEFERRED: top and bottom not solid (see follow_up). CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:39:14Z · @conductor

Arcane levitator: range with stacking, lift, cushion, no fall damage, redstone with the 'powered' state, vis and sparkles; players are moved by their own client. Compiled and unit-tested, no scenario
