---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-projectiles-a
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-spell-2', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Spell projectiles A: fire, ice, explosion, holy, energy blast

EntitySpellProjectile base in projectile.rs: the impact list, the update list, the spell effect list, ricochet count, penetration, damage, silk touch and blocks broken. Kinds: FireProjectile, IceProjectile, ExplosionProjectile (flaming, power 6 for Explosions), HolyProjectile (power 8), EnergyBlastProjectile (the blaster and bazooka base). The impacts run through the chain's impact functions and return Acts; the glue (glue/projectile.rs) spawns the entity with its owner and carries the entity data. The numbers for each use are in the spec's Simple spells and Paradigms sections. Done: make contract-check MOD=blood_magic clean for the five entity ids; L3 scenarios (impact per kind, ricochet count) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. Read only if the spec leaves a doubt: EnergyBlastProjectile.

Size: ~140k tokens.
Covers: fire_projectile, ice_projectile, explosion_projectile, holy_projectile, energy_blast_projectile
Read first: spec Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool), Simple spells (common/spell/simple), Spell projectile bodies (fire, ice, explosion, holy, lightning, water, mud, teleport, wind)
Java: EntitySpellProjectile#onImpact, FireProjectile, IceProjectile, ExplosionProjectile, HolyProjectile
Files: mods/blood_magic/src/spell/projectile.rs, mods/blood_magic/hooks/src/glue/projectile.rs
