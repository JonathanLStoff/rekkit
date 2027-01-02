---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-bore-gui
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-7', '@thaumcraft-3-textures-3', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane bore: screen

The 176x141 screen: two slots, shift-click, the nearly broken mark over a slot and the half-size property text. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: arcane_bore
Read first: spec Arcane Bore block entity
Java: GuiArcaneBore:14-69, ContainerArcaneBore:9-66
Files: mods/thaumrust_3/src/arcane_bore_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_screen.rs

## Comments

### 2026-12-28T15:45:17Z · @domain-builder

[domain-builder] done: Arcane bore screen: panel, nearly-broken mark and half-size property text drawn from the slots' stacks; shift-click is the engine's own and follows the original's routing. Compiled and unit tested; not played, and it cannot open until the missing menu file is added.
Files: mods/thaumrust_3/src/arcane_bore_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done. TEST: cargo test on the domain crate passes (821 tests, 4 of them new); cargo clippy on the domain crate passes; make contract-check OWNER=domain-builder is clean; cargo check of the hooks crate passes. cargo clippy -D warnings on the hooks crate fails on other files; a run without -D warnings names no arcane_bore file. DEFERRED: none. CORE-NEEDS: none. arcane_bore.rs, the file of a finished ticket, got one method, screen_draw_v2, which calls arcane_bore_screen::draw: it belongs to the part that owns the block entity. Shift-click needs no code of ours: horizon-client/src/menu.rs:2615 (Kind::Mod) routes as ContainerArcaneBore:32-66 does, with menu_slot_rules as the filter (read in the source, not played). The mark is drawn under the item, as in the original, which draws it in the background layer (GuiArcaneBore:31-37). The radius without Potency is tc::arcane_bore_screen::RADIUS; arcane_bore_dig can use it.

## Resolution

### 2026-12-28T15:45:17Z · @conductor

Arcane bore screen: panel, nearly-broken mark and half-size property text drawn from the slots' stacks; shift-click is the engine's own and follows the original's routing. Compiled and unit tested; no
