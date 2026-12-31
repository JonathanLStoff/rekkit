---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-capacitor
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal-7', '@thaumcraft-3-aura-8', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal capacitor

Stores 100 vis, one in or out per 100 ticks by the nodes' levels against their base, brightness by the amount, saving. Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): capacitor glue: vis on the item (thaumcraft-3-capacitor). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: crystal_capacitor, node_magnet
Read first: spec Crystal Capacitor block entity, Aura nodes and vis
Java: TileCrystalCapacitor:23-67
Files: mods/thaumrust_3/src/crystal_capacitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_capacitor.rs

## Comments

### 2026-12-28T06:43:10Z · @domain-builder

[domain-builder] done: The crystal capacitor takes or gives 1 vis per 100 ticks, saves and syncs storedVis, and keeps its vis on its item with a tooltip. Unit tests, clippy and contract-check pass; no scenario was played.
Files: mods/thaumrust_3/src/crystal_capacitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_capacitor.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test (domain and hooks crates) pass; cargo clippy -D warnings on the domain crate pass; the hooks crate builds, with no clippy warning in crystal_capacitor.rs (its unused-code warnings are in other tickets' files); make contract-check OWNER=domain-builder clean. NOT PLAYED: the 22 scenarios, which wait for step 8. In particular set_placed_by, block_drops and the client sync are compiled only. DECISIONS: storedVis is a plain Short in the block entity's nbt, not machine::store, because the scenarios read and merge it directly; it is there from the start as 0. The loot table therefore copies amount 0 too, so a new Hooks::block_drops method in lib.rs takes a 0 off the drop, and an empty capacitor should stack with new ones; no second drop is pushed. The wait is not saved, as in the Java, so a capacitor acts at once after a chunk reload. With no node in range the wait does not start and it looks again every tick, also as in the Java. The tooltip is left out at 0, as the contract says (the Java shows it for any tag). FOR THE RENDERER (thaumcraft-3-crystal-11): glue::blocks::crystal_capacitor::stored(&nbt) gives the vis and tc::crystal_capacitor::green(vis) the colour; the resting model still shows one fixed look until that ticket. The node_magnet attributes of the core itself belong to crystal_core.rs, not to this ticket's files. During the work aura::within_base was missing from glue/aura.rs for some minutes while someone else edited it; it was back at the next build and this ticket did not change that file. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T06:43:10Z · @conductor

The crystal capacitor takes or gives 1 vis per 100 ticks, saves and syncs storedVis, and keeps its vis on its item with a tooltip. Unit tests, clippy and contract-check pass; no scenario was played.
