---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-render-starfield
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-empty-4', '@thaumcraft-3-magic-4', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Star field of holes and mirrors

The moving star field on the faces of a hole that touch solid blocks and on a linked mirror, the glass of an unlinked one, and the sparkles. Draw through the renderer or display hooks the engine has; if one is missing, report it and draw the resting model. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): draw the Portable Hole star field and edge sparkles for empty_space (thaumcraft-3-draw); empty_space sparkles at its edges, and when it opens and closes (thaumcraft-3-empty-6). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: empty_space, mirrors
Read first: spec Block entity renderers
Java: TileHoleRenderer:20-106, TileHoleRenderer:548-584, TileMirrorRenderer:562-637, TileHole:108-216
Files: mods/thaumrust_3/src/render/starfield.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_starfield.rs

## Comments

### 2026-12-28T07:27:04Z · @domain-builder-pro

[domain-builder-pro] done: Holes draw the moving star field on their solid walls and sparkle along their edges and when they open and close; linked mirrors draw it inside their frame under the sheen, unlinked ones their flat glass. Compiled, unit tested and the shader validated; not yet seen in the game.
Files: mods/thaumrust_3/src/render/starfield.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_starfield.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/starfield.wgsl, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/star_tunnel.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/star_field.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/mirror_sheen.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/mirror_glass.png, mods/thaumrust_3/asset-map.json, planning/mods/thaumrust_3.engine/render.md
STATUS: done. TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass (537); cargo clippy --all-targets -- -D warnings on it pass; hooks crate tests pass (194), clippy there has no line on render_starfield. starfield.wgsl was parsed and validated with naga 31.0.1 behind a copy of the engine's prelude (scratch crate in target/fleet/tmp_star, which fetched naga from crates.io). NOT PLAYED: nothing was seen in the game, no scenario was run. contract-check: no problem on empty_space or mirrors; magic_mirror has 6 texture problems, owner asset-smith (follow_up); the mod as a whole still has about 154 from other tickets. HOW: one quad a face and sheet, the 16 layers added up in the shader from numbers worked out in Rust; a unit test compares those numbers with the original's matrices for all layers and three axes. 16 quads a face as in the original would pass the engine's 4,096 quads a view with one long tunnel. At most 1,200 faces a view, the nearest. DIFFERENCES FROM THE ORIGINAL: (1) the opening sparkle shows to every player near; the original only shows it to the one who used the item, which the client is not told. (2) a mirror's stars and glass lie just in front of its model (1/16 from the wall), the original has them recessed at 0.01 and 0.02 behind the frame's rim. (3) beyond 64 blocks nothing is drawn, the original's block entity distance. FILES OUTSIDE MY TWO: the shader, the four sheets with their asset-map entries, the five hook lines in lib.rs, and two lines in render.md. A hole's age is read through serde because its field is private. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:27:04Z · @conductor

Holes draw the moving star field on their solid walls and sparkle along their edges and when they open and close; linked mirrors draw it inside their frame under the sheen, unlinked ones their flat gl
