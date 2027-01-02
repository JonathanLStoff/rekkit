---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-wood
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-shared', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wood golem: gathers items

Goals to walk to, pick up and bring home the dropped items its filter allows; the put-in-home-container goal is shared with the clay golems. Done: the wood golem's scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): golem work goals must call glue::blocks::marker::around (thaumcraft-3-golem-28).

Size: ~140k tokens.
Covers: wood_golem
Read first: spec Engine support, Wood golem entity
Java: AIGotoItemEntity#a, AIPickupItemEntity#a, AIPickupItemEntity#c, AIPlaceHomeInv#a, AIPlaceHomeInv#c
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/gather.rs

## Comments

### 2026-12-28T17:13:39Z · @hook-engineer

[hook-engineer] done: The wood golem fetches dropped items within 10 blocks of home (12 with spectacles) that its filter allows, and puts them in its home container; compiled and unit tested, not played.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/gather.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. HOOKS: EntityPart::register_goals -> Gatherer -> goals golem_at_container (1) and golem_fetch_item (3); EntityPart::general_entity_tick -> tick -> puts the load in the home container, picks up within 1.5 blocks, chooses the next item every 3 ticks; entity_leave_level -> gather::left -> drops its notes. GAPS: none in horizon. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 8 unit tests in gather.rs pass. No scenario was played. For the clay golems: call gather::put_home(host, entity) each tick and add the goal gather::AtContainer at priority 1 (also in entities.md). marker::around (thaumcraft-3-golem-28) is not called here: AIGotoItemEntity, AIPickupItemEntity and AIPlaceHomeInv use no markers, so it stays for the clay and stone golems. Differences from the original: a walk is given up after 100 ticks without a new block (Walk's rule) instead of 200 ticks; a double chest is filled as one inventory, not the clicked half first; only vanilla chests and trapped chests open their lid. As in the original, an item it can see but never reach keeps it trying and it does not go home meanwhile.

## Resolution

### 2026-12-28T17:13:39Z · @conductor

The wood golem fetches dropped items within 10 blocks of home (12 with spectacles) that its filter allows, and puts them in its home container; compiled and unit tested, not played.
