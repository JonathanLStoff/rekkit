---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be2-altar-render
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infusion-7', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infusion altar: streams and floating wand

Particles in the aspect colour from each source in use to the altar, and the wand floating over it. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call the wisps and arcs from the nitor and the infusion altar, and the sparkle from the Hoe of Growth (thaumcraft-3-call-16). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: infusion_altar
Read first: spec Infusion Altar block entity, Block entity renderers
Java: TileInfusionWorkbench#g
Files: mods/thaumrust_3/src/render/infusion_altar.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_infusion_altar.rs

## Comments

### 2026-12-28T16:21:00Z · @domain-builder-pro

[domain-builder-pro] done: The wand floats, bobs and leans over the infusion altar, and motes in the aspect's colour stream to it from each source in use. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/render/infusion_altar.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_infusion_altar.rs, planning/mods/thaumrust_3.engine/render.md, planning/mods/thaumrust_3.engine/world.md
TEST: `cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings` pass. `cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml` FAILS on one test of another ticket's file, 926 pass: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash (see follow_ups); the four tests of this ticket pass. Hooks crate: `cargo test infusion_altar` pass, and clippy names nothing in render_infusion_altar.rs; with -D warnings the hooks crate still fails on unused functions in files of other tickets. `make contract-check` is not clean: 118 problems in the mod, one of them for infusion_altar, its block model (content, see follow_ups).
HOW: a second part on the altar's block entity type, registered by the glue module, so no line in hooks/src/lib.rs was needed. The wand and the sources come from what the altar already syncs. Which sources are in use is worked out on the client from the slots of its open menu, as in the original (ContainerInfusionWorkbench#a, doSourcesMatch): only a player who opened the altar sees streams; they go on after the screen closes and are gone after a reload until it is opened again. Calls particle_light::essentia_arc, which had no caller (the altar's part of thaumcraft-3-call-16).
DIFFERENCE FROM THE JAVA: the original only rewrites the aspects in use when it gets to the infusion check, so its streams can go on after the wand was taken out or the grid makes something else. Here, following the spec ('from each source in use'), they stop then, if that happens while this player has the screen open.
UNCONFIRMED IN PLAY: that the engine passes screen_draw_v2 to this second part too (its documentation says every registered hook runs), the wand's orientation, and the look of the motes. The engine shows no mod particle beyond 32 blocks (the original: 50).
DEFERRED: none.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T16:21:01Z · @conductor

The wand floats, bobs and leans over the infusion altar, and motes in the aspect's colour stream to it from each source in use. Compiled and unit-tested, not played.
