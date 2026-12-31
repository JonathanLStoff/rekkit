---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-golems
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-4', '@thaumcraft-3-golem-4', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem screens: clay, stone, tallow, wood, iron

One screen with the parts each golem has: slots, colour picker, amount switch, guardian checks, the golem's line and its picture. Stone is clay without the switch. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): golem screens register with golems::body::set_screen and pause the golem (thaumcraft-3-golem-22); golem screens must register with golems::body::set_screen and pause the golem (thaumcraft-3-golem-25). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~160k tokens.
Covers: golems
Read first: spec Golem screens, Golems
Java: GuiGolemClay:36-140, GuiGolemTallow:26-77, GuiGolemIron:24-60, ContainerGolemClay:8-84, ContainerGolemWood:8-61, ContainerGolemIron:6-45
Files: mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs

## Comments

### 2026-12-28T06:58:19Z · @domain-builder

[domain-builder] partial: The five golem screens are written and compile, but three hook lines in lib.rs are missing: until they are in, a golem stays paused after its screen closes and clicks do not show on the client.
Files: mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_clay.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_clay_smart.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_stone.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_stone_smart.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_tallow.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_tallow_smart.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_wood.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_wood_smart.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_iron.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_iron_smart.json
STATUS: partial; stopped by the token budget (200k of context).

LEFT, in this order:
1. mods/thaumrust_3/hooks/src/lib.rs, none of it is in yet (an edit script was refused and wrote nothing): in level_tick_post's server branch `glue::blocks::golem_screens::tick(host);`; in server_stopped `glue::blocks::golem_screens::stopped();`; a new method `fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) { glue::blocks::golem_screens::closed(host, event); }` (when last searched for, early in the ticket, the file had no menu_closed).
2. planning/mods/thaumrust_3.engine/screens.md, add: (a) golem_screens.rs is a mob's screen: its slots are an ENTITY_ITEMS handler made with r.entity_capability(&ENTITY_ITEMS, kind, |host, entity, ()| Option<Box<dyn ResourceHandler<ItemResource>>>); all golems with slots have it already, the advanced too; capacity is the whole limit, not the space left. (b) A menu file with 0 slots is refused: declare one, place it far outside the window, refuse items in menu_slot_rules. (c) menu_screen knows only the menu's name: another slot layout needs another menu type. (d) back_mod_menu_slots refuses all places when one does not resolve; passing fewer places than slots is allowed. (e) For a menu without a block the part's hook is blockless_menu_still_valid {player, menu, pos, eye, valid}, not menu_still_valid. (f) draw.entity(&GuiEntity::existing(entity), GuiEntityView::new([x0, y0, x1, y1], pixels_per_block, offset_y, GuiEntityLook::At(host.cursor()))): the box is given by its corners.
3. Run the checks again.

TEST: before the last rustfmt of the two .rs files: cargo test (thaumrust_3) pass, 451 and 1; cargo clippy --all-targets -D warnings pass; hooks cargo test pass, 178; contract-check OWNER=domain-builder clean. Not run again after rustfmt. The hooks crate warns that closed, tick and stopped are unused until step 1 is done.

NOT PLAYED: no scenario was run and nothing was seen on screen. The golem's box and size in the panel ([0, 18, 40, 78], 50 pixels a block) are my estimate from GuiGolemClay#drawGolem, not the spec's (51, 75), where it would stand behind the text at x 40: compare with the original. That a slot write in a refused click is rolled back rests on attachments being part of the transaction, as railcraft's cart_menus.rs assumes; not checked.

DECISIONS: a golem stays paused until the last player closes its screen (the original resumes at the first). The sound is minecraft:ui.button.click for random.click. The smart tallow golem shows its second slot and it takes nothing, as the original's inventory has one (EntityGolemTallow:32).

DEFERRED: the advanced clay and stone screens (golem_screens_advanced.rs, their own files); ContainerGolemTallow's updateCarried on closing (the held item it shows is part of the golem's looks).
CORE-NEEDS: none.

### 2026-12-28T06:58:19Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T07:04:06Z · @domain-builder

[domain-builder] done: Golem screens (clay, stone, tallow, wood, iron) are written and now wired into the mod's hooks; unit tests and contract-check pass, scenarios not played yet.
Files: mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_*.json (10 files, by the progress notes), planning/mods/thaumrust_3.engine/screens.md
This run only did the three open steps. lib.rs: golem_screens::tick in level_tick_post (server), golem_screens::stopped in server_stopped, new method menu_closed calling golem_screens::closed. engine/screens.md already held the learned lines, so nothing was added. The previous report was no longer in the inbox, so any follow_ups only it held are not repeated here.
TEST: cargo test mods/thaumrust_3: pass (451). cargo clippy mods/thaumrust_3 -D warnings: pass. cargo test hooks: pass (186). make contract-check OWNER=domain-builder: clean. cargo clippy hooks -D warnings: FAILS with 91 errors in the lib; the build warnings of the same crate are unused code in other tickets' glue files, none in golem_screens.rs or lib.rs.
DEFERRED: none of the code; the 35 scenarios were not played (step 8).
CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:04:06Z · @conductor

Golem screens (clay, stone, tallow, wood, iron) are written and now wired into the mod's hooks; unit tests and contract-check pass, scenarios not played yet.
