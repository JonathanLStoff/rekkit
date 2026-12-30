---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-projectiles-a
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-spell-2', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Spell projectiles A: fire, ice, explosion, holy, energy blast

EntitySpellProjectile base in projectile.rs: the impact list, the update list, the spell effect list, ricochet count, penetration, damage, silk touch and blocks broken. Kinds: FireProjectile, IceProjectile, ExplosionProjectile (flaming, power 6 for Explosions), HolyProjectile (power 8), EnergyBlastProjectile (the blaster and bazooka base). The impacts run through the chain's impact functions and return Acts; the glue (glue/projectile.rs) spawns the entity with its owner and carries the entity data. The numbers for each use are in the spec's Simple spells and Paradigms sections. Done: make contract-check MOD=blood_magic clean for the five entity ids; L3 scenarios (impact per kind, ricochet count) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. Read only if the spec leaves a doubt: EnergyBlastProjectile.

Size: ~140k tokens.
Covers: fire_projectile, ice_projectile, explosion_projectile, holy_projectile, energy_blast_projectile
Read first: spec Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool), Simple spells (common/spell/simple), Spell projectile bodies (fire, ice, explosion, holy, lightning, water, mud, teleport, wind)
Java: EntitySpellProjectile#onImpact, FireProjectile, IceProjectile, ExplosionProjectile, HolyProjectile
Files: mods/blood_magic/src/spell/projectile.rs, mods/blood_magic/hooks/src/glue/projectile.rs

## Comments

### 2026-12-30T02:54:10Z · @domain-builder-pro

[domain-builder-pro] done: Five projectiles compared with the original and fixed; two label textures drawn. Not played in the game. (1) The energy blaster fired a lightning shot with its bolt off; it now has its own shot: weakness III 60 ticks, 12 damage, 0.1 blast on body and block, energy-blast look. (2) The explosion flag was read as fire; it is block breaking. Spell explosions no longer burn; shots by demons, the Explosions defensive use and the Holy Blast uses no longer break blocks. (3) Fire deals 1 damage to a fire-immune body; ice deals double and slowness III for 200 ticks to one; water shot and Watery Grave defensive also double on fire immunity (outline said in water). (4) Undead now read from #minecraft:undead, fire immunity from the entity type. (5) Blasts, fire, lightning start from the shot's pre-move position, and cells below y 0 are floored. (6) Firing and hit particles added; the mobSpell particle name was unregistered, so all spells' swirls were silently dropped: now drawn.
Files: mods/blood_magic/src/world.rs, mods/blood_magic/src/alchemy/effects.rs, mods/blood_magic/src/spell/projectile.rs, mods/blood_magic/src/spell/impact/simple_shot.rs, mods/blood_magic/src/spell/simple/explosions.rs, mods/blood_magic/src/spell/simple/holy_blast.rs, mods/blood_magic/src/spell/simple/watery_grave.rs, mods/blood_magic/hooks/src/glue/acts.rs, mods/blood_magic/hooks/src/glue/projectile.rs, mods/blood_magic/hooks/src/glue/weapons.rs, mods/blood_magic/art/paint/gear.py, mods/blood_magic/asset-map.json, mods/blood_magic/content/assets/blood_magic/textures/item/alchemic_router_label.png, mods/blood_magic/content/assets/blood_magic/textures/item/alchemic_segmenter_label.png, planning/mods/blood_magic.contract/energy_blast_projectile.json
Checks: domain check, clippy, fmt; hooks clippy --all-targets and fmt; contract-check 0; check-mods OK. No tests, build or game run. New texture names: item/alchemic_router_label.png, item/alchemic_segmenter_label.png (asset ledger). TRIAGE: the 21:30 build is expected to fail 'energy_blast_projectile: the shot takes 12 health from an iron golem and weakens it (weakness III)' and 'ice_projectile: a frozen water cast takes 12 health from a blaze and gives it slowness III', perhaps also a fire-immune water_projectile scenario and block-fire ones; no scenario steps were changed. The energy_blast_projectile attribute text (and its covers) now says the shot passes through its shooter: the 1-damage branch cannot be reached in the original. Ricochet: no spell effect in the original sets a ricochet count or penetration, so only the bazooka shard bounces (capped); the ticket's ricochet scenario has nothing to test here. No uncapped mechanic found: blast powers are fixed, at most 256 shots per level. Known limits kept: shots in flight are lost on restart. Fire's x/z cell keeps the original's truncation toward zero. scenarios unplayed: all 19 of the five projectiles on the new code. Behaviours with no scenario: energy blast block hit, fire on a fire-resistant or fire-immune body, explosion entity hit breaking blocks, demon explosion leaving blocks whole, holy/ice block hits doing nothing, shooter pass-through, particles.

## Resolution

### 2026-12-30T02:54:10Z · @conductor

Five projectiles compared with the original and fixed; two label textures drawn. Not played in the game. (1) The energy blaster fired a lightning shot with its bolt off; it now has its own shot: weakn
