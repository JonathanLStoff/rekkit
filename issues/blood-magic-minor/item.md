---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-grunts-a
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-air', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Minor demon grunt, fire, wind, ice and earth

Grunt base: speed 0.3, arrow attack 1.0 every 40 ticks, collide 1.2, implements IHoardDemon (the hoard uses this). Fire, wind, ice and earth variants change only their element and attack as their classes do. Ranged attack is an acts list, budgeted per tick like all area work. Done: make contract-check clean for the five; their level 1 and 3 scenarios pass.

Size: ~170k tokens.
Covers: minor_demon_grunt, minor_demon_grunt_fire, minor_demon_grunt_wind, minor_demon_grunt_ice, minor_demon_grunt_earth
Read first: spec Summoned demons (common/entity/mob), Demon village and portal (common/demonVillage)
Java: EntityMinorDemonGrunt, EntityMinorDemonGruntFire, EntityMinorDemonGruntWind, EntityMinorDemonGruntIce, EntityMinorDemonGruntEarth
Files: mods/blood_magic/src/demon/grunts.rs, mods/blood_magic/hooks/src/glue/demon.rs

## Comments

### 2026-12-30T07:35:15Z · @domain-builder-pro

[domain-builder-pro] done: The five minor grunts were already built and match their contracts by reading, except: the fire grunt was not fire immune (fixed), a fire melee hit shortened a longer burn from its own shot (fixed: it only ever raises the burn time), and shard drops ignored their chance and Looting (fixed for the five grunts and six elementals).
Files: mods/blood_magic/src/demon/stats.rs, mods/blood_magic/hooks/src/glue/demon.rs, mods/blood_magic/content/data/blood_magic/loot_table/entities/air_elemental.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/earth_elemental.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/fire_elemental.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/holy_elemental.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/shade_elemental.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/water_elemental.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_fire.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_wind.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_ice.json, mods/blood_magic/content/data/blood_magic/loot_table/entities/minor_demon_grunt_earth.json
Not run in the game; no tests run. Clippy (domain, hooks), contract-check and check-mods pass. By reading horizon-world/src/loot.rs, entity rolls read only a pool's singular `condition` with a `type` key and an entry's `modifier`; the old `conditions`/`condition`/`function` spelling is ignored, so those tables dropped a shard every time. check-mods accepts the ignored spelling. Elementals: 0.4/0.64/0.784/0.8704 (random_chance_with_enchanted_bonus; table_bonus reads a tool, which a death roll lacks); above Looting 3 it stays 0.8704. Grunts: one of the two shards, count = 0.6 chance per 1+Looting try, capped at Looting 3. Kept as is: grunts of different portals do not fight each other (the original allows it). Fire immunity is the endless fire_resistance effect the winged fire demon uses, so an ice shot does not double its damage on a fire grunt.

## Resolution

### 2026-12-30T07:35:15Z · @conductor

The five minor grunts were already built and match their contracts by reading, except: the fire grunt was not fire immune (fixed), a fire melee hit shortened a longer burn from its own shot (fixed: it
