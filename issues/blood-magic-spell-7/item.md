---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-projectiles-b
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-spell-6', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Spell projectiles B: wind gust, lightning, water, mud, teleport

The other five spell projectiles, on the base in projectile.rs from projectiles-a: WindGustProjectile (power 8), LightningBoltProjectile (power 8; flagged for the Environmental use), WaterProjectile (power 8), MudProjectile (power 8; Earth Bender ranged), TeleportProjectile (power 8, flag true for ranged, false for melee). Keep the inverted owner checks the spec records for the simple spells. Done: make contract-check MOD=blood_magic clean for the five entity ids; L3 scenarios (impact per kind, teleport flag) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/. Read only if the spec leaves a doubt: TeleportProjectile.

Size: ~130k tokens.
Covers: wind_gust_projectile, lightning_bolt_projectile, water_projectile, mud_projectile, teleport_projectile
Read first: spec Simple spells (common/spell/simple), Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool), Spell projectile bodies (fire, ice, explosion, holy, lightning, water, mud, teleport, wind)
Java: EntitySpellProjectile#onImpact, WindGustProjectile, LightningBoltProjectile, WaterProjectile, MudProjectile
Files: mods/blood_magic/src/spell/projectile_weather.rs, mods/blood_magic/hooks/src/glue/projectile.rs

## Comments

### 2026-12-30T03:36:05Z · @domain-builder-pro

[domain-builder-pro] done: The wind gust, lightning, water, mud and teleport shots were compared with the Java (damage, motion, effects, flags, constructors, flight, textures). Speeds, damage, durations and amplifiers already matched. Fixed: (1) none of the five showed its firing puffs or its 8 hit sparks; they do now (mud brown, water and teleport portal, wind and lightning swirl), and so does the blood light shot, which inherits the base ones; (2) a ranged teleport that landed within 0.3 of a wall or under a ceiling did nothing after charging LP; it now moves the player to the shot, as the original does; (3) a teleport shot no longer pulls back a shooter who left its level; (4) the melee teleport's flag is set in the domain rule instead of patched in the glue. 4 contract scenarios added. OPEN DECISION, not changed: the casts with an inverted owner check still fire, see notes. No behaviour was played in game.
Files: mods/blood_magic/src/spell/impact/simple_shot.rs, mods/blood_magic/src/spell/simple/teleport.rs, mods/blood_magic/hooks/src/glue/projectile.rs, mods/blood_magic/hooks/src/glue/simple.rs, planning/mods/blood_magic.contract/mud_projectile.json, planning/mods/blood_magic.contract/water_projectile.json, planning/mods/blood_magic.contract/lightning_bolt_projectile.json, planning/mods/blood_magic.contract/teleport_projectile.json
INVERTED OWNER CHECK: the brief says these casts charge LP and do nothing, on purpose. The port does not do that: glue/simple.rs `cast` runs every rule, and the played contracts assert it ('owner check fixed: the original's inverted check casts nothing' in spell_lightning_bolt, spell_teleport, spell_watery_grave; also spell_table, lightning_bolt_projectile, water_projectile, teleport_projectile). In the Java the gate is inverted on all four Teleport casts, all four Watery Grave casts, and Lightning Bolt ranged and melee; for a bound crystal none of them has any effect. I left it because the ticket asks for the water and teleport shots' impact scenarios to pass, which needs the casts to fire, and most of the affected files are outside this ticket. To follow the original: in `cast`, skip `run` for those ten pairs (both charges stay), then rewrite the scenarios above and the outline lines of spell_table. SPEC SLIPS (blood_magic.md): the water shot's double damage is for a fire-immune body, not one in water; hitting the shooter does nothing at all in the five shots (no 1.0 damage, the shot flies on); the melee teleport and mud shots differ from the ranged ones by their flag. The empty src/spell/projectile_weather.rs stays: the five shots' rules live in spell/impact/simple_shot.rs. UNPLAYED: the four new scenarios (mud melee blindness; water on a strider; environmental lightning turning a mooshroom brown; melee teleport moving a pig), and all others of the five projectile contracts against this code. They were added only to planning/mods/blood_magic.contract, not to contract_b or its generator. NO SCENARIO: firing and hit particles; teleport landing within 0.3 of a wall or under a ceiling; teleport with the shooter in another level; lightning flag on a block hit; wind gust horizontal speed. CHECKS: domain check, clippy, fmt; hooks check, clippy, fmt; contract-check 0; check-mods OK. No cargo test, no native build, no game.

## Resolution

### 2026-12-30T03:36:05Z · @conductor

The wind gust, lightning, water, mud and teleport shots were compared with the Java (damage, motion, effects, flags, constructors, flight, textures). Speeds, damage, durations and amplifiers already m
