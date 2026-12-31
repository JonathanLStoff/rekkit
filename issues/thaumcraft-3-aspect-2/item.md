---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-aspect-icon
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-20', '@thaumcraft-3-textures-16', '@thaumcraft-3-textures-17', '@tc3-gate-contracts-merged', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aspect icon drawing

Declare the aspect_icon module in glue/client/mod.rs, keeping what is declared there. One function for every screen, HUD and tooltip: an aspect icon at a place, with amount, bonus, backing, grey form and opacity. Done: a level 5 picture of a coloured, a grey and a backed icon with amount and bonus matches the original's layout. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~60k tokens.
Read first: spec Aspect icon
Java: UtilsFX:411-487
Files: mods/thaumrust_3/hooks/src/glue/client/aspect_icon.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs

## Comments

### 2026-12-28T06:24:19Z · @hook-engineer

[hook-engineer] done: Aspect icon drawing is written, declared and unit tested (coloured, grey, backing, amount, bonus, opacity). Nothing calls it yet, so no picture has been taken in the game.
Files: mods/thaumrust_3/hooks/src/glue/client/aspect_icon.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done
HOOKS: hooks API -> client_tick_post -> aspect_icon::client_tick counts unpaused ticks for the bonus sparkle. Drawing is no hook of its own: a screen, HUD or tooltip calls AspectIcon { amount, bonus, backing, grey, opacity, ..AspectIcon::new(aspect) }.draw(draw, [x, y]) with its DrawContext.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 5 unit tests pass. Clippy: only dead_code warnings in this file, because it has no caller yet.
NOT VERIFIED: the level 5 picture. The unit tests compare the draw calls' places, sizes, tints and sprites with the numbers of UtilsFX#drawTag; they do not show how the engine renders them.
DIFFERENCES FROM THE JAVA: at GUI scale 1 the original skips its half scale and draws double size at doubled coordinates; ours is always 16x16, as the spec says. The sparkle runs on client ticks, not the player's age, so only its phase can differ.
ENGINE: DrawContext::text_scaled(&mut self, text: &str, at: [f32; 2], argb: u32, shadow: bool, scale: f32), at = top left; horizon-mod-vocab/src/host/draw.rs:157; added to screens.md.

## Resolution

### 2026-12-28T06:24:19Z · @conductor

Aspect icon drawing is written, declared and unit tested (coloured, grey, backing, amount, bonus, opacity). Nothing calls it yet, so no picture has been taken in the game.
