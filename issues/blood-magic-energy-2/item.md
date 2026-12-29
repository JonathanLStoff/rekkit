---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-bazooka
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-energy', '@blood-magic-spell-7', '@blood-magic-contracts-7', '@blood-magic-contracts-8', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Energy bazooka and its two projectiles

EnergyBazooka fires the main projectile (EntityEnergyBazookaMainProjectile, extends EnergyBlastProjectile) and the secondary (EntityEnergyBazookaSecondaryProjectile, 28 methods). The Java decides how the secondary is spawned: read it in ranges and keep it. LP from the owner's soul network (core-network). The spec has no section for the bazooka: say in the report what the spec lacks. Done: make contract-check MOD=blood_magic clean for the three ids; L3 scenarios (main and secondary spawn, LP paid) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. Not in the spec: read the EnergyBazooka constructor and the secondary projectile (getRicochetMax) in the Java.

Size: ~120k tokens.
Covers: energy_bazooka, energy_bazooka_main, energy_bazooka_secondary
Read first: spec Energy Blaster and Energy Bazooka, Energy Bazooka projectile family
Java: EnergyBazooka, EntityEnergyBazookaMainProjectile, EntityEnergyBazookaSecondaryProjectile
Files: mods/blood_magic/src/spell/bazooka.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/hooks/src/glue/projectile.rs
