---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-2
labels:
- key:contracts-demons-b
- mod:blood_magic
- role:test-smith
- step:2
- ticket
---

# blood_magic: Contracts of demons, writer b

Write planning/mods/blood_magic.contract_b/<id>.json for each id covered, through the generator planning/mods/blood_magic.contract_b/gen_demons.py: shape, facing, face sprites, GUI slots, sprite, stack size, durability, from the Java and the spec, and one scenario per attribute of the id at its level (planning/mods/blood_magic.features.json). Screens get photo or expect_photo. Quirks of the original stay and are named in the contract (planning/classic-bug-policy.md). Never read the other writer's folder. Save after every 6 ids. Done: contract-check reports nothing about these ids that a contract file can answer. Ids: arcane_pedestal, arcane_plinth, demon_portal, demon_chest, demon_crystal, fallen_angel, lower_guardian, bile_demon, winged_fire_demon, small_earth_golem, ice_demon, boulder_fist, shade, minor_demon_grunt, air_elemental, water_elemental, earth_elemental, fire_elemental, shade_elemental, holy_elemental, minor_demon_grunt_fire, minor_demon_grunt_wind, minor_demon_grunt_ice, minor_demon_grunt_earth, minor_demon_grunt_guardian, minor_demon_grunt_guardian_wind, minor_demon_grunt_guardian_fire, minor_demon_grunt_guardian_ice, minor_demon_grunt_guardian_earth, energy_blast_projectile, fire_projectile, ice_projectile, explosion_projectile, holy_projectile, wind_gust_projectile, lightning_bolt_projectile, water_projectile, mud_projectile, teleport_projectile, energy_bazooka_main, energy_bazooka_secondary, blood_light_projectile, meteor.

Size: ~200k tokens.
Covers: arcane_pedestal, arcane_plinth, demon_portal, demon_chest, demon_crystal, fallen_angel, lower_guardian, bile_demon, winged_fire_demon, small_earth_golem, ice_demon, boulder_fist, shade, minor_demon_grunt, air_elemental, water_elemental, earth_elemental, fire_elemental, shade_elemental, holy_elemental, minor_demon_grunt_fire, minor_demon_grunt_wind, minor_demon_grunt_ice, minor_demon_grunt_earth, minor_demon_grunt_guardian, minor_demon_grunt_guardian_wind, minor_demon_grunt_guardian_fire, minor_demon_grunt_guardian_ice, minor_demon_grunt_guardian_earth, energy_blast_projectile, fire_projectile, ice_projectile, explosion_projectile, holy_projectile, wind_gust_projectile, lightning_bolt_projectile, water_projectile, mud_projectile, teleport_projectile, energy_bazooka_main, energy_bazooka_secondary, blood_light_projectile, meteor
Read first: spec Demon base (EntityDemon), Summoned demons (common/entity/mob), Projectiles (common/entity/projectile, ids 0-13), Demon summons (SummoningRegistry, AlchemicalWizardry init lines 1443-1577), Meteors (common/summoning/meteor), Demon village and portal (common/demonVillage)
Files: planning/mods/blood_magic.contract_b/gen_demons.py
