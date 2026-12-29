---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-blaster
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-dynamic', '@blood-magic-spell-6', '@blood-magic-contracts-5', '@blood-magic-contracts-6']
---

# blood_magic: Energy blaster

EnergyBlast (extends EnergyItems, 10 methods): one EnergyBlastProjectile per use, LP paid from the owner's soul network before the spawn (core-network). The projectile is energy_blast_projectile (projectiles-a). The spec has no section for the blaster: read the 10 methods in ranges and keep its numbers as the Java has them; do not invent any. Done: make contract-check MOD=blood_magic clean for energy_blaster; L3 scenarios (fires once, LP paid) and L4 (LP powers it) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. Not in the spec: read the EnergyBlaster and EnergyBazooka constructors for damage, LP per shot and durability.

Size: ~90k tokens.
Covers: energy_blaster
Read first: spec Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool), Energy Blaster and Energy Bazooka
Java: EnergyBlast, EnergyBlastProjectile
Files: mods/blood_magic/src/spell/blaster.rs, mods/blood_magic/hooks/src/glue/spell_items.rs
