---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-special-items
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-3', '@thaumcraft-3-contract-4', '@thaumcraft-3-entity', '@tc3-gate-contracts-merged', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magic and following items

Two general entities holding a stack, with their own tick, pickup, saving and item renderer. Offer spawn functions for the crucible, wand conversions and elemental tools. Done: both entities' scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: magic_item, following_item
Read first: spec Engine support, Magic and following items
Java: EntitySpecialItem#j_, EntitySpecialItem#c_, EntityFollowingItem#j_, RenderSpecialItem#a, RenderFollowingItem#a
Files: mods/thaumrust_3/hooks/src/glue/entities/special_items.rs

## Comments

### 2026-12-28T05:24:42Z · @hook-engineer

[hook-engineer] done: Magic item and following item: tick, pickup, saving, renderer and spawn functions are written and wired; their unit tests pass. Not played in game: the two entity type files do not exist yet (first follow_up).
Files: mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: entity_tick_pre -> special_items::tick -> the original's move, drag, lava, push out of blocks, age, damage, pickup; projectile_impact -> special_items::impact -> engine hits never count; register_entity_renderers and register_entity_render_state_modifiers -> the bobbing, turning stack and the magic item's ten rays; model_baking_completed -> the rays' texture.
SPAWN: spawn_magic_item (crucible), spawn_still_magic_item (the wand's Thaumonomicon: no gravity, no motion), spawn_following_item(.., Target::Entity or Target::Point, sparkle type). `at` is the original's y, the middle of the item.
DIFFERS FROM THE TICKET: both are thrown types on the snowball template, not general entities. The engine cannot move a general entity, and it drops the root keys Item and Age that the scenarios summon with and read.
KNOWN DIFFERENCES: the rays blend normally, not additively (no additive render type was found for entity renderers). Sparkles are vanilla dust and bubbles vanilla bubble_pop. Explosions and water currents do not act on them; lava and fire do. No achievements on pickup. /data keeps showing the summoned Age and Item count; the live ones are in the attachment.
NOT VERIFIED IN GAME: anything; in particular the drawing, saving across a chunk reload and the flight through blocks were only read from the engine's source.
GAPS: the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test of the hooks crate: 100 passed; clippy: no errors, its only warnings on special_items.rs are that the spawn functions have no caller yet.

## Resolution

### 2026-12-28T05:24:42Z · @conductor

Magic item and following item: tick, pickup, saving, renderer and spawn functions are written and wired; their unit tests pass. Not played in game: the two entity type files do not exist yet (first fo
