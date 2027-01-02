---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: declare the attribute rows of our mobs: worn gear gives them nothing and warns 100 times a minute

# thaumrust_3: declare the attribute rows of our mobs: worn gear gives them nothing and warns 100 times a minute

In the full run the log has 412 lines `equipment attributes of thaumrust_3:angry_zombie <id>: movement attribute: UnknownEntity`: the engine has no attribute row for our mobs, so what a zombie wears or holds gives it no armour,
damage or speed, and every tick warns. The engine makes a row only for a mob that a mod declares: `Registrar::declare_entity_attributes(id, template, attributes)` (horizon/crates/horizon-mod-api/src/parts/entity_attributes.rs, used at
horizon-client/src/game/runtime/resource_load.rs:450-470, read only). We never call it; the values stand only in content/data/thaumrust_3/horizon/entity*/<mob>.json.
1. Declare a row for every living mob of ours (angry_zombie, giant_angry_zombie, firebat, wisp, the golems, iron_golem_guardian) with its template and the values of its JSON file, so that both say the same: a test compares them
   (or one is made from the other).
2. These were filed as engine gaps and may be gone with the rows: `/attribute` cannot read or change a mod mob's armour, `attribute_base` / `LivingRef::attribute_base` is None for our mobs, a mob's armour attribute cannot be changed,
   no minecraft:scale for our entity types (the template's row has it). Where our code works round one of them (search the glue of the golems, zombies and wisp for the workaround and its comment), see that nothing counts twice now:
   a golem's armour with Iron Plating and Visor, the giant's size, health and damage, a zombie's 5 armour plus what it wears. Take a workaround out only where that is simple and safe; else leave it and say so.
3. Say in the report which of the gaps in 2 are gone.

Acceptance
- [ ] Rows declared, the test of 1, nothing counted twice (tests).
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks, mods/thaumrust_3/src, mods/thaumrust_3/tests, mods/thaumrust_3/content/data/thaumrust_3/horizon

## Comments

### 2026-12-29T16:38:20Z · @hook-engineer

[hook-engineer] done: All 12 living mobs declare their attribute row, made from their entity_type file. A golem's Plating and Visor armour is now its armour attribute, and the per-hit correction that stood in for it is gone. Unit tests, check-mods and agent-gate pass; not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/attribute_rows.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done
HOOKS: Registrar::declare_entity_attributes -> attribute_rows::register -> one row for each of angry_zombie, giant_angry_zombie, firebat, wisp, the 7 worker golems and iron_golem_guardian, parsed at registration from the included entity_type JSON (template and attributes). LivingRef::set_attribute_base -> golems/body.rs set_attributes -> also writes minecraft:armor from GolemState::armor. living_incoming_damage -> golems::hurt -> only ends the pause and refuses cactus damage now.
TESTS: every_mob_with_attributes_has_the_row_of_its_file reads the entity_type folder, so a new mob with attributes and no row fails; a_zombies_own_armour_is_five; the_engine_refuses_no_part covers the registration. The 3 tests of the removed armour correction went with it; GolemState's own test still has 8/9/12/13. The write of the armour attribute itself has no unit test: save() skips attributes in tests, as the fake host has none.
NOT PLAYED: what follows is from reading the engine's code. A full run should confirm that the 'equipment attributes of ... UnknownEntity' lines are gone, and a hit on a guardian with Plating and Visor.
NOTHING TWICE: (a) Golem: the engine's hit armour (mobs/armor.rs values) reads the live map or the stored base, so the attribute alone counts; had the old correction stayed beside an attribute write, it would have counted twice. Saved golems get the attribute at their first tick. (b) Zombies: row armour 5 plus the worn items' modifiers, once. (c) Giant's damage: the engine's melee takes the base and the main-hand item once; giant_base already subtracts the weapon's modifier, which it can now read, so a weapon grows with the anger as intended (before, it read no modifier and took the weapon as 0). (d) Giant's health is only the row's 60; its size is only the entity_size hook, and we set no scale.
GAPS OF ITEM 2: gone: attribute_base is None for our mobs; /attribute cannot read or change their armour; a mob's armour cannot be changed. Partly gone: minecraft:scale exists on our mobs and can be read and written, but in the engine code I read, a mob's box takes its scale from extra.model_scale, which I saw set from the attribute only on a remote client. So the giant keeps its entity_size hook.
LEFT: must_set keeps its None case (an unreadable base is written), harmless.
GAPS: see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test of hooks pass.

## Resolution

### 2026-12-29T16:38:20Z · @conductor

All 12 living mobs declare their attribute row, made from their entity_type file. A golem's Plating and Visor armour is now its armour attribute, and the per-hit correction that stood in for it is gon
