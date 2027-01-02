---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-flux-goo-look
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-flowers', '@thaumcraft-3-flowers-2', '@thaumcraft-3-flux', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Flux goo: sloping surface

The see-through surface, each corner as high as the highest of the four cells round it, full under more goo, no faces between goo. Try the hook register_block_state_models (horizon/crates/horizon-mod-vocab/src/hooks/register_block_state_models.rs); if it cannot see neighbours, keep the eight flat layer models and report it as a horizon gap. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: flux_goo
Read first: spec Flux Goo, Engine support
Java: BlockFluxGooRenderer:14-60, BlockFluxGooRenderer#getFluidHeight
Files: mods/thaumrust_3/src/render/flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_flux_goo.rs

## Comments

### 2026-12-28T15:16:12Z · @domain-builder

[domain-builder] done: Flux goo is drawn with the original's sloping, see-through surface, through add_section_geometry. Compiled and unit-tested, not yet seen in the game.
Files: mods/thaumrust_3/src/render/flux_goo.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_flux_goo.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done. HOW: register_block_state_models picks one model a state and cannot see neighbours, as the ticket feared, but it is no horizon gap: add_section_geometry (horizon/crates/horizon-mod-vocab/src/hooks/add_section_geometry.rs) gives a mod quads in the chunk mesh with the neighbours readable. The part hook block_render_visibility leaves the eight flat models out of the world; blockstate and models are unchanged and still serve the item and the falling goo. If the state table cannot be built, the flat models stay. RULES from BlockFluxGooRenderer and BlockFluxGoo#a:41-44: corner = highest of four cells, 1 under goo; no faces between goo; top always drawn unless goo is above; sides and bottom hidden by opaque blocks and ice; shades 1, 0.5, 0.8, 0.6; light of the cell each face looks into. The original compares materials and gives goo that of clay (agi.z), so clay counts as one layer, and full from above; ported the same. TEST: cargo test (mod crate) pass, 748, 8 of them new; cargo clippy (mod crate) pass; make contract-check OWNER=domain-builder pass; hooks crate tests pass, 259; hooks crate clippy -D warnings fails, but it names neither my glue file nor lib.rs. The contract has no notes asking for unit tests. NOT CHECKED: no scenario played and nothing looked at in the game. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:16:12Z · @conductor

Flux goo is drawn with the original's sloping, see-through surface, through add_section_geometry. Compiled and unit-tested, not yet seen in the game.
