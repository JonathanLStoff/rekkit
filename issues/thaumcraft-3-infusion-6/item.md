---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be2-altar-sources
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infusion-5', '@thaumcraft-3-crucible-5', '@thaumcraft-3-arcane-6', '@thaumcraft-3-warded-4', '@thaumcraft-3-recipe', '@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infusion altar: finding aspects

The best source per aspect within 12 x 5 x 12, looked for every 20 ticks while there is a wand and a grid item and on a grid change; whether a recipe is satisfied, what is missing, and taking the aspects. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: infusion_altar, infusion_crafting
Read first: spec Infusion Altar block entity, Infusion crafting
Java: TileInfusionWorkbench:50-126, SlotCraftingInfusionWorkbench#a
Files: mods/thaumrust_3/src/infusion_altar/sources.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_sources.rs

## Comments

### 2026-12-28T16:08:09Z · @domain-builder

[domain-builder] done: The infusion altar's aspect search, check and payment are written and compile; 7 new unit tests pass. Nothing calls them until the altar's block entity (thaumcraft-3-infusion-7) exists, so nothing was played.
Files: mods/thaumrust_3/src/infusion_altar/sources.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_sources.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done. TEST: `cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml`: FAIL, 896 passed, 1 failed (render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash, not this ticket's file; it fails alone too); all 14 infusion_altar tests pass. Domain crate clippy with -D warnings: pass. contract-check OWNER=domain-builder: pass. Hooks crate: compiles; clippy with -D warnings fails on dead code and lints in many files. In infusion_altar_sources.rs the only warnings are 'never used', which go away once infusion-7 calls it. For infusion-7: call tick(game, pos, in_use, &mut sources) each tick (searches every 20 ticks of game time; true = remake the result and sync), find on a grid change and before a result is taken, Sources::satisfy for the offer, take(game, &sources, &aspects) for the payment, load/store for the block entity's `sources` entry. The screen uses Sources::needs (by name, found or missing), the renderer Sources::used. DELIBERATE DIFFERENCES: take checks every source first and takes nothing if one falls short, where the original ignored the result; a search counts as changed when any source, amount or position differs, not only the totals; the original's skip of the world's lowest layer (y 0) is not copied. DEFERRED: none. CORE-NEEDS: none. No engine lookup in horizon/ was needed.

## Resolution

### 2026-12-28T16:08:09Z · @conductor

The infusion altar's aspect search, check and payment are written and compile; 7 new unit tests pass. Nothing calls them until the altar's block entity (thaumcraft-3-infusion-7) exists, so nothing was
