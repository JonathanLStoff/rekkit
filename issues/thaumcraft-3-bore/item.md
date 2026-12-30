---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-render-bore
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-8', '@thaumcraft-3-particles-3', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Bore: turning head and beams

The head swinging to its target, the spinning emitter shown with a wand in, vortex and jar, the two beams and the digging particles. Draw through the renderer or display hooks the engine has; if one is missing, report it and draw the resting model. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): arcane bore renderer: head swing, emitter, vortex and jar core (thaumcraft-3-arcane-27). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: arcane_bore
Read first: spec Block entity renderers
Java: TileArcaneBoreRenderer:13-79, TileArcaneBore:283-404
Files: mods/thaumrust_3/src/render/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_arcane_bore.rs

## Comments

### 2026-12-28T15:58:17Z · @domain-builder-pro

[domain-builder-pro] partial: The bore's renderer is written (swinging head, emitter, vortex, jar, two beams with flash) and the hooks crate compiled with it, but it is not wired into lib.rs, its unit tests have never run, and clippy and make contract-check were not run. Stopped by the token budget.
Files: mods/thaumrust_3/src/render/arcane_bore.rs, mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_devices.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp_look.rs, mods/thaumrust_3/hooks/src/glue/net.rs
STATUS: partial.

TEST: `cargo check --manifest-path mods/thaumrust_3/hooks/Cargo.toml`: compiled, with dead_code warnings (only the first 50 lines of output were read). `cargo test --manifest-path mods/thaumrust_3/Cargo.toml`: NOT RUN TO THE END, the test build failed twice at another ticket's src/research_table/mod.rs:459 (E0282); that line was gone at the last look. So the 12 new tests in src/render/arcane_bore.rs, the 2 in the glue file and the existing crystal beam tests (beam_blades now calls the new blades()) have never run on this code. clippy, make contract-check and the scenarios: not run.

LEFT, in order:
1. hooks/src/lib.rs has no lines for this renderer as far as I know: my edit was in a command the budget hook refused. The file was reported as changed on disk at that moment, probably by another ticket; I did not look. After each `glue::client::particle_bore::X` line add the same for `glue::blocks::render_arcane_bore`: client_tick(host); resources_loaded(host) in client_setup and in client_resources_reloaded; pipelines(event); draw(host, event). Until then there are no beams and the heads of removed bores are not forgotten. The bore itself, its head and emitter need no line: they hang on the part made in register.
2. Run cargo test and clippy for both crates and fix what fails.
3. Alpha of vortex.png and jar.png: not settled whether a mod's block entity quads and model parts blend fractional alpha or cut it out. horizon-client-render/src/block_entity_render.rs:1334 speaks of a blended entity path for sprites with fractional alpha; I did not find out whether a mod's BlockEntityDraw takes it. If it cuts out, the jar may hide the discs. The jar is drawn last, after the discs.
4. Engine reference, not yet written to planning/mods/thaumrust_3.engine/render.md: `draw.light() -> u32` reads the light to restore after `set_light`, which takes 16 x sky in bits 0..8 and 16 x block in bits 8..16; `unlit(false)` restores the latest set_shade and set_light; `level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None) -> Option<ClipHit>` {miss, block, face, location, inside, world_border} compiles with a ClientHost; the domain crate has no let chains (its edition is before 2024), the hooks crate has.

HOW IT WORKS: the still block model is hidden with block_render_visibility and the bore drawn whole, so the head is not shown twice. The head's state is kept on the client by place, ticked in block_entity_client_tick, told of each block by Message::BoreDig, and runs while the synced `running` is 1. Beams and flash are additive pipelines (Glow) in submit_custom_geometry.

ASSUMED, not checked in the game: that the synced `running` can be read from BlockEntityRef::data on the client; that the resting pose equals the block models. The head of TileArcaneBore#dig (the lines before 225) was not read: that it works only once the head has swung is taken from Digger::swing.

DIFFERENT FROM THE ORIGINAL: the beams of a broken bore vanish at once instead of fading for three ticks; a beam's growth in its first four ticks is interpolated by tick, not by the last frame's size.

OTHER FILES TOUCHED: swing, model and cell only became pub; net.rs got one match arm.

DEFERRED: none beyond the list above.
CORE-NEEDS: none.

### 2026-12-28T16:26:38Z · @domain-builder-pro

[domain-builder-pro] done: The arcane bore's renderer is written and wired: head swing and aim, spinning emitter with a wand in, vortex and jar core, two beams with their flash. Unit tests pass and the bore's files are lint-clean; nothing has been played or seen in the game. The orange beam stays invisible until beam2.png is in textures/block (open ticket tc3-art-2).
Files: mods/thaumrust_3/src/render/arcane_bore.rs, mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/src/arcane_bore_dig.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_devices.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp_look.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
STATUS: done.
TEST: cargo test (mods/thaumrust_3) pass, 937 unit tests; cargo test (hooks) pass, 328; cargo clippy -D warnings on the domain crate pass. Clippy -D warnings on the hooks crate FAILS, with no finding in the bore's files, net.rs or lib.rs (see follow_up). make contract-check MOD=thaumrust_3 FAILS with 118 problems for the mod; none of its lines names the bore.
NOT RUN: the 33 contract scenarios (step 8), and no look at the bore in the game: the drawing is checked by unit tests and by reading the engine only.
WIRING: five calls in hooks/src/lib.rs (client_tick, resources_loaded twice, pipelines, draw); Message::BoreDig is handled in glue/net.rs. An earlier agent on this bead made the small changes in crystals.rs (blades split out), arcane_bore_dig.rs, render_devices.rs and wisp_look.rs (made pub). The digging particles are glue/client/particle_bore.rs, from another ticket.
TEST CHANGED: the_beams_end_at_what_they_hit_with_a_flash failed because the test was wrong, not the code. Facing up, TileArcaneBore:328-330 gives tRadZ = 180 - 0 + 180 = 360, so the original's head makes a whole turn to its block and sweeps back once maxPause is over (:356-358); after 40 ticks the test measured in mid-sweep. It now digs down, where no turn is needed. The behaviour is kept as in the original, so a bore facing up will be seen making that turn.
ENGINE (read in horizon, not played): block entity quads and model parts go through the 'Entities' pipeline, alpha blended, cutout below 0.1, depth written, quads not back-face culled. render.md section 1 is corrected.
DEFERRED: the 0.8 opacity of the second and third vortex disc (TileArcaneBoreRenderer:55, :63), since quad takes an RGB tint only; they are drawn at full opacity. The jar core's inner faces may show through its translucent sides, which the original culls.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T16:26:38Z · @conductor

The arcane bore's renderer is written and wired: head swing and aim, spinning emitter with a wand in, vortex and jar core, two beams with their flash. Unit tests pass and the bore's files are lint-cle
