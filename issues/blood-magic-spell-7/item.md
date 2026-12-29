---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-projectiles-b
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-spell-6', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Spell projectiles B: wind gust, lightning, water, mud, teleport

The other five spell projectiles, on the base in projectile.rs from projectiles-a: WindGustProjectile (power 8), LightningBoltProjectile (power 8; flagged for the Environmental use), WaterProjectile (power 8), MudProjectile (power 8; Earth Bender ranged), TeleportProjectile (power 8, flag true for ranged, false for melee). Keep the inverted owner checks the spec records for the simple spells. Done: make contract-check MOD=blood_magic clean for the five entity ids; L3 scenarios (impact per kind, teleport flag) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. Read only if the spec leaves a doubt: TeleportProjectile.

Size: ~130k tokens.
Covers: wind_gust_projectile, lightning_bolt_projectile, water_projectile, mud_projectile, teleport_projectile
Read first: spec Simple spells (common/spell/simple), Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool), Spell projectile bodies (fire, ice, explosion, holy, lightning, water, mud, teleport, wind)
Java: EntitySpellProjectile#onImpact, WindGustProjectile, LightningBoltProjectile, WaterProjectile, MudProjectile
Files: mods/blood_magic/src/spell/projectile_weather.rs, mods/blood_magic/hooks/src/glue/projectile.rs
