---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: crystal tooltips (Current Owner, Coords, Bound Dimension) not shown

BlankSpell.java:28-47 and ItemComplexSpellCrystal.java:28-47 add these lines; the tooltip lives in glue/network.rs, not owned here.

## Comments

### 2026-12-28T23:39:23Z · @worker

[worker] partial: Demon crystal placing (block face and water ray), its owner tag and its capture on death are written; the capture and the owner's use are not wired yet.
Files: mods/blood_magic/hooks/src/glue/demon_placer.rs, mods/blood_magic/hooks/src/glue/sacrifice.rs, mods/blood_magic/hooks/src/glue/demon_placer.rs
TEST: scripts/qa/lint_hooks.sh blood_magic, 2 of 3 runs, exit 101 from glue/sigil_holding.rs only (MOD unused, keys unused). My files are clean. Borrow checking may not have run on the crate. No tests, nothing tried in game.
OWNER: the demons are zombie-template content (content/data/blood_magic/horizon/entity_type/*.json, template minecraft:zombie), which is not tameable, so living_set_tamed and living_owner do not apply. planning/mod-api.md gives entity_merge_nbt and the summon nbt. The owner is kept as a spawn tag `blood_magic_owner_<uuid>` (summon nbt Tags list); owner_of(host, entity) reads it with entity.tags(host). shortcut: the Tags list in the summon nbt is trusted, not yet proven in game.
CRYSTAL PLACING: use_on (block face, Java func_77648_a) and use_item (water in the sight ray with level.clip ClipFluid::SourceOnly, reach 5 blocks, Java func_77659_a, spawns on the water block's corner as the Java does). The crystal is taken from the hand before the spawn and given back with set_held if summon refuses; a creative player keeps it. Demon id is read from custom data `demon_id` (the Java demonID, the Demon.java_id in blood_magic/src/demon/stats.rs), mapped to the content name; only Drop::Crystal kinds.
CAPTURE: the Java writes demonName and ownerName on the crystal in EntityDemon.func_70628_a when a demon with its crystal flag dies. Port: glue::demon_placer::died(host, event) drops a crystal with custom data demon_id and demon_owner (owner's UUID, from the owner tag), skipped when the dagger of sacrifice marked the demon (forgo_crystal, the Java's setDropCrystal(false)). The drop uses game.level.pop_resource at the entity's position.
NOT WIRED (dead_code allowed on owner_of and died until they are): glue/mod.rs has `mod demon_placer;` private; lib.rs must reach it.
DIFFERENCE: the Java also copies the stack's custom name and the owner's name; not copied. Owner name is not stored, only the UUID. The Java sets the demon sitting when a name is stored; not copied. The plinth summon (glue/summon.rs) is unchanged: its demons have no owner tag, which the Java may not do either; not checked.
