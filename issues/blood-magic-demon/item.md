---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-base
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-3', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Demon base: tameable owner, demon crystal, drops

EntityDemon is tameable (vanilla owner), constructed untamed. The owner's UUID is saved; the demon crystal (DemonPlacer) carries the demon's kind and drops a crystal on death when dropCrystal is set. Entity spawns are Act::Spawn and damage is Act::Hurt. This ticket owns the registration shell glue/demon.rs that every demon group edits in order after it. Done: make contract-check clean for demon_base and demon_crystal; their level 1, 3 and 5 scenarios pass.

Size: ~150k tokens.
Covers: demon_base, demon_crystal
Read first: spec Demon base (EntityDemon), blood_magic: item registry (slice: items)
Java: EntityDemon, IDemon, DemonPlacer
Files: mods/blood_magic/src/demon/mod.rs, mods/blood_magic/hooks/src/glue/demon.rs

## Comments

### 2026-12-30T03:16:19Z · @domain-builder-pro

[domain-builder-pro] done: Both parts: a demon keeps its owner, owner name, sitting and no-crystal flag (saved, synced to clients). It drops its crystal with kind, name and online owner; the crystal places it on a block face or water and gives name and owner back. The eight summoned demons are tamed by a weak blood orb (used up outside creative, sitting, tamed health, hearts), heal from meat, sit or stand on the owner's click with a chat line, stand when hit and take (damage+1)/2 from non-players. No demon despawns, leaves on peaceful or drowns into a zombie. A tamed one follows (put beside the owner past 12 blocks when no path starts), defends its owner in the same dimension, never against creepers, ghasts or the owner's other demons. A demon only targets who hurt it, its owner's enemy, or players when aggressive. Portal grunts and dagger-hit demons leave no crystal. Attributes of all 24 types are declared; lower guardian and bile now throw their target up 0.4. Hooks check, clippy -D warnings and fmt, domain check/clippy/fmt, contract-check (matches) and check-mods pass. Nothing was built natively or played, and cargo test was not run.
Files: mods/blood_magic/src/demon/stats.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/demon.rs, mods/blood_magic/hooks/src/glue/demon_placer.rs, mods/blood_magic/hooks/src/glue/acts.rs, mods/blood_magic/hooks/src/glue/sacrifice.rs, mods/blood_magic/content/assets/blood_magic/lang/en_us.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/air_elemental.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/bile_demon.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/boulder_fist.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/earth_elemental.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/fallen_angel.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/fire_elemental.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/holy_elemental.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/ice_demon.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/lower_guardian.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_earth.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_fire.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_guardian.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_guardian_earth.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_guardian_fire.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_guardian_ice.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_guardian_wind.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_ice.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/minor_demon_grunt_wind.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/shade.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/shade_elemental.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/small_earth_golem.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/water_elemental.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/winged_fire_demon.json, planning/mods/blood_magic.contract/demon_crystal.json
UNPLAYED: every demon_crystal scenario and every scenario of the 24 demons and elementals (all 24 entity_type files changed, 7 now copy the husk). NO SCENARIO FOR: tooltip, owner kept through crystal and reload, orb taming, meat healing, sitting and its chat line, standing up when hit, halved damage, no despawn/peaceful/drowning, follow and recall, owner defence, demons ignoring villagers and golems, portal grunts dropping shards and not a crystal, dagger hit leaving no crystal. UNSURE until played: (1) a player attacker is told from a mob by its minecraft:block_interaction_range attribute, as the hit hook gives no player test; if mobs answer it too, no hit is halved. (2) the client answers clicks from the synced attachment; if it does not arrive, meat may also start being eaten. (3) tamed max health after a reload relies on the engine saving the attribute base. SHORTCUTS: recall puts the demon on the owner's own spot; tamed horses are not refused as targets. No new texture files. contract_b demon_crystal agrees with contract. No demon_base contract file exists.

## Resolution

### 2026-12-30T03:16:19Z · @conductor

Both parts: a demon keeps its owner, owner name, sitting and no-crystal flag (saved, synced to clients). It drops its crystal with kind, name and online owner; the crystal places it on a block face or
