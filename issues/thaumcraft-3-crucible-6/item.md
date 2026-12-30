---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-render-jars
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crucible-5', '@thaumcraft-3-warded-4', '@thaumcraft-3-brain', '@thaumcraft-3-particles-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crucible fluid, jars and brain

The crucible surface at its height with froth and bubbles, the essentia level and colour in a jar, wobbling, and the brain turning to a player or orb. Draw through the renderer or display hooks the engine has; if one is missing, report it and draw the resting model. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): make the machine renderers use the six model sheets (thaumcraft-3-make-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: crucible, warded_jar, brain_in_a_jar
Read first: spec Block entity renderers
Java: TileCrucibleRenderer:9-26, TileCrucible#getFluidHeight, TileCrucible#handleColors, TileJarRenderer:18-100, TileJar:16-59
Files: mods/thaumrust_3/src/render/essentia.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_essentia.rs

## Comments

### 2026-12-28T15:59:12Z · @domain-builder-pro

[domain-builder-pro] done: The crucible's water surface, the warded jar with its essentia (level, colour, light, wobble) and the brain in a jar (turning, bobbing, brine, wobble) are drawn. Compiled and unit tested, not seen in the game.
Files: mods/thaumrust_3/src/render/essentia.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_essentia.rs, planning/mods/thaumrust_3.engine/render.md
TEST: `cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml`: 889 pass, 1 FAILS, not ours: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash (another ticket was editing that file). All 8 tests of render::essentia pass. `cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings`: pass. Hooks: `cargo test render_essentia` passes (1 test); hooks clippy with -D warnings FAILS on functions other tickets have not wired yet and one collapsible_if in special_items.rs:780, with nothing in render_essentia.rs. contract-check: 117 problems in the mod, 1 on a block of this ticket (the crucible's model, content-author, see follow_up). No scenario was played.

HOW: the water is a fluid_box as thin as a surface, at Crucible::fluid_height, only when full (TileCrucibleRenderer:10); above 500 aspects it covers the rim. Froth, bubbles and overflow were already made by glue/blocks/crucible.rs (client_tick), so nothing was added for them. Both jars' block models are left out of the world by block_render_visibility and drawn whole with ModelJar's boxes, because they wobble; items keep the model. Wobble comes from WOBBLES and LOOKS, the brain's turn from LOOKS. The brain bobs by the client's animation clock, not the player's age (same period, other phase). No line in lib.rs was needed; the module was already declared.

UNCERTAIN, to look at in the game: the original draws the glass and brine without writing depth (ModelJar:33-50), which the engine's model_part does not offer. The glass is drawn last, so what is inside should show, but its far sides may be hidden behind its near ones.

DEFERRED: none of the code. The essentia shows tinted still water until its own texture is installed (follow_up).

CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:59:12Z · @conductor

The crucible's water surface, the warded jar with its essentia (level, colour, light, wobble) and the brain in a jar (turning, bobbing, brine, wobble) are drawn. Compiled and unit tested, not seen in
