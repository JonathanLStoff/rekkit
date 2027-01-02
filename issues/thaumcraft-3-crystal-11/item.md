---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-render-crystals
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal-10', '@thaumcraft-3-crystal-9', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal core, capacitor and node beam

The core spinning and rising by its speed, the beam to the node and pillar runes, the capacitor brightening with its vis. Draw through the renderer or display hooks the engine has; if one is missing, report it and draw the resting model. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): crystal core and capacitor renderers must not draw over the resting models (thaumcraft-3-crystal-16). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: crystal_core, crystal_capacitor
Read first: spec Block entity renderers
Java: TileCrystalCoreRenderer:13-125, TileCrystalCapacitorRenderer:12-63, TileCrystalCore:58-91
Files: mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs

## Comments

### 2026-12-28T06:50:08Z · @domain-builder-pro

[domain-builder-pro] done: The core's twenty crystals spin and rise with its speed with a ray burst in the middle, the capacitor's eight cubes bob and go from white to magenta with their vis, and the core's two beams to its node are wired. Not seen in the game yet. Two content changes are needed: until then the resting crystals show under the moving ones, and the beams are not drawn because their two textures are missing.
Files: mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/src/crystal_core.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done.
TEST: cargo test on mods/thaumrust_3: pass (433). cargo clippy --all-targets -D warnings on it: pass. cargo test on the hooks crate: pass (178; its crystal tests again after the last edit). Clippy on the hooks crate: nothing for render_crystals.rs. make contract-check MOD=thaumrust_3: fails with 165 problems, none of them names crystal_core or crystal_capacitor.
NOT TESTED: nothing was looked at in the game and no scenario was played.
HOW: the renderers are parts of their own (block_entity_part_on_block), so crystal_core.rs and crystal_capacitor.rs of the glue are unchanged. src/crystal_core.rs got one method, Spins::working. lib.rs got lines in client_tick_post, client_setup, client_resources_reloaded, register_render_pipelines, submit_custom_geometry and model_baking_completed. The pillar runes were already done in glue crystal_core.rs. The tooltip, formulas and caps the contract notes ask for were tested already in the capacitor's and core's files; this ticket adds tests of the looks.
DEFERRED / DIFFERENT: (1) the rays are laid over the background, not added to it, and show from both sides: a block entity cannot blend additively (magic items do the same). (2) The beams' 50 block sight is checked each frame, not once when a beam is made. (3) They turn by the game time, not the time of day. (4) Fancy graphics are assumed: the engine has no fast setting.
BEAMS: pipelines thaumrust_3:core_beam and core_beam_inner reuse the shader thaumrust_3:runes (sheet times colour). They are optional: without the sheets the log has one error for each and no beam is drawn.
CORE-NEEDS: none. Java's Random is mod_api::LegacyRandom.
ENGINE REFERENCE: render.md now has block_entity_part_on_block, render_shape, dynamic textures and the repeating pipeline uv.

## Resolution

### 2026-12-28T06:50:08Z · @conductor

The core's twenty crystals spin and rise with its speed with a ray burst in the middle, the capacitor's eight cubes bob and go from white to magenta with their vis, and the core's two beams to its nod
