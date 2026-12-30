---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-gear-goggles
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-6', '@thaumcraft-3-crucible-5', '@thaumcraft-3-item-92', '@thaumcraft-3-thaumium-3', '@thaumcraft-3-thaumium-4', '@thaumcraft-3-thaumium-6', '@thaumcraft-3-warded-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Goggles of Revealing: aspects on the block looked at

The aspect icons on a jar, alembic or crucible while the goggles are worn, growing in to 0.3; the pickaxe uses the same drawing up to 0.5. The aura HUD and nodes are the HUD part's. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: goggles_of_revealing
Read first: spec Goggles, robes and Traveller boots, Engine support
Java: RenderEventHandler:45-78, RenderEventHandler:82-137
Files: mods/thaumrust_3/hooks/src/glue/items/worn_draw.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs

## Comments

### 2026-12-28T16:33:42Z · @hook-engineer

[hook-engineer] done: With the Goggles of Revealing on, the aspects of the warded jar, alembic or crucible looked at are drawn as tinted icons with their amounts; compiled, unit tested and wired, not played.
Files: mods/thaumrust_3/hooks/src/glue/items/worn_draw.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/digits.wgsl, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/aspect_tags.png, mods/thaumrust_3/asset-map.json, planning/mods/thaumrust_3.engine/render.md
STATUS: done. HOOKS: register_render_pipelines -> worn_draw::pipelines -> two translucent pipelines, the original icon sheet and the digits; client_setup and client_resources_reloaded -> worn_draw::resources_loaded -> resolves them; submit_custom_geometry -> worn_draw::draw -> icons and amounts at the block under the crosshair. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; cargo test in hooks: 342 passed, 7 of them new (growth, rows of five, facing and place, order, digits, which blocks reveal, the pickaxe's reset). make contract-check: nothing listed for goggles_of_revealing; its 118 problems are on other contracts, those seen are test-smith placeholders. No scenario was played: the look in game, the draw order of the two pipelines and the digits' shader on a GPU are unconfirmed. Outside my listed files: I added one texture (a copy of ss_tags_1.png, since pipelines sample only the block and item atlases) with its asset-map entry, and one shader. Differences from the original: growth runs at 60 steps a second instead of one a frame; the digits' shapes are in the shader, so a resource pack's font does not change them; icons are unlit instead of light 220. As in the original, the size does not shrink when one looks away: only the pickaxe restarts it. The growth tends to 0.31, so the pickaxe's limit of 0.5 is never reached (RenderEventHandler:37-39). Clippy warns only that worn_draw::found is unused, until the pickaxe calls it. The other goggles scenarios (armour, HUD, vis discount, Repair, bolts) are not touched by this file and were not checked here.

## Resolution

### 2026-12-28T16:33:42Z · @conductor

With the Goggles of Revealing on, the aspects of the warded jar, alembic or crucible looked at are drawn as tinted icons with their amounts; compiled, unit tested and wired, not played.
