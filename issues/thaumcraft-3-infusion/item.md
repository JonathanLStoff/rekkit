---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-infusion
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-3', '@thaumcraft-3-infusion-7', '@thaumcraft-3-recipe', '@thaumcraft-3-casting-4', '@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-aspect-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infusion altar screen

The 176x187 screen on the altar's block entity: slots, the aspects needed and missing, charge, cost and warnings. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: infusion_crafting
Read first: spec Infusion altar screen, Infusion crafting
Java: GuiInfusionWorkbench:33-147, ContainerInfusionWorkbench:13-127
Files: mods/thaumrust_3/src/infusion_altar_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_screen.rs

## Comments

### 2026-12-28T16:18:30Z · @domain-builder

[domain-builder] done: The infusion altar's screen draws the needed aspects (missing ones pulse faintly) with their tooltip, the wand's charge, the cost, the dim result and the warnings. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/infusion_altar_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done. TEST: cargo test (domain crate): 922 passed, 1 failed; the failure is render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash, not this ticket's, and it fails when run alone too. All tests of infusion_altar_screen pass. cargo clippy -D warnings (domain crate): pass. make contract-check OWNER=domain-builder: clean. Hooks crate: compiles, clippy names nothing in the altar's files, its 2 infusion_altar tests pass; with -D warnings it fails on other files (follow_up). WIRING: infusion_altar.rs (be2-altar-craft's file) got two changes: screen_draw_v2 calls infusion_altar_screen::draw, and a new screen_tooltip calls ::tooltip. No line in lib.rs was needed. HOW: the client finds the recipe from the slots, its own research and the synced recipes (arcane first, then infusion); which aspects are found comes from the `sources` in the altar's block entity. Texts reuse arcane_worktable_screen::overlay, moved to this panel's places (charge y 77, cost y 49, warning y 85, centre x 140). DEVIATION: missing aspects pulse by the level's game time, the original uses the player's ticksExisted; only the phase differs. Aspects show without a wand on the altar too, as in GuiInfusionWorkbench:69-87. DEFERRED: none; no contract scenario was played. CORE-NEEDS: none. The contract infusion_crafting has no `notes`. screens.md is 16,854 bytes with my one line, over the 16,000 it may have; it was over before.

## Resolution

### 2026-12-28T16:18:30Z · @conductor

The infusion altar's screen draws the needed aspects (missing ones pulse faintly) with their tooltip, the wand's charge, the cost, the dim result and the warnings. Compiled and unit-tested, not played
