---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:sg-villager-look
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-texture', '@thaumcraft-3-wizard', '@thaumcraft-3-wizard-2', '@thaumcraft-3-wizard-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wizard villager: drawn with his skin

Make a wizard villager show the original skin on the vanilla villager body, in every biome type. First check whether the engine draws a mod profession's texture by itself; if so this file stays an empty register function. If not, draw it with register_entity_renderers for wizards only, and report the gap as a follow_up (horizon: ...). Done: the skin scenario passes and a screenshot shows no biome robe through it. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: wizard_villager
Read first: spec Engine support, Wizard villager look
Files: mods/thaumrust_3/hooks/src/glue/worldgen/villager_look.rs

## Comments

### 2026-12-28T16:52:49Z · @hook-engineer

[hook-engineer] done: The engine draws the wizard's skin over the biome robe by itself, so villager_look.rs keeps an empty register, with 3 unit tests. Read from the engine source and the texture; not seen in the game yet: no scenario played, no screenshot taken.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/villager_look.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: none needed. horizon-client mobs/render.rs:1391-1411 draws type texture, then textures/entity/villager/profession/<name>.png of a mod profession, then the level badge; the mcmeta hat 'full' hides the biome's head and hat.
SKIN: compared with thaumcraft/resources/wizard.png in assets/direwolf20/mods/Thaumcraft.zip: 0 pixels differ and all are opaque outside the hat and hat rim areas, which are cleared. The unit test pins the file's hash, so whoever replaces the art must compare again and update it.
TESTS: skin hash, hat metadata, nugget offer twice as likely: 3 passed.
NOT DONE: the 'skin covers every biome's robe' scenario and its screenshot, left for step 8.
GAPS: the two horizon follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass. cargo clippy -D warnings on the hooks crate fails, on other tickets' files only (follow_up).

## Resolution

### 2026-12-28T16:52:49Z · @conductor

The engine draws the wizard's skin over the biome robe by itself, so villager_look.rs keeps an empty register, with 3 unit tests. Read from the engine source and the texture; not seen in the game yet:
