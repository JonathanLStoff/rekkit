---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: SpawnBody::Thrown in LevelRef::spawn_entity spawns nothing

It always answers None, as does any EntitySpawn.owner. Way round in use: host.summon with Motion nbt, then ProjectileRef::set_owner.
