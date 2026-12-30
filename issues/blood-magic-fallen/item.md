---
created: 2026-12-28
updated: 2026-12-29
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-mobs-a
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-demon', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Fallen angel, lower guardian, bile demon, winged fire demon

Fallen Angel (id 20): speed 0.3, arrow attack 1.0 every 40 ticks, range 15. Lower Guardian (id 21): speed 0.3; its class is the one in the outline features, AI read with java-show. Bile Demon (id 22): speed 0.2, size 1.3 by 2.0, melee and follow. Winged Fire Demon (id 23): speed 0.3, 200 health untamed, melee 2, flight. Ranged shots are acts (Spawn of the projectile kind, not the projectile logic). Done: make contract-check clean for the four; their level 1, 3 and 4 scenarios pass.

Size: ~170k tokens.
Covers: fallen_angel, lower_guardian, bile_demon, winged_fire_demon
Read first: spec Summoned demons (common/entity/mob), Demon base (EntityDemon)
Java: FallenAngel, EntityBileDemon, EntityWingedFireDemon
Files: mods/blood_magic/src/demon/mobs_a.rs, mods/blood_magic/hooks/src/glue/demon.rs

## Comments

### 2026-12-30T03:54:11Z · @domain-builder-pro

[domain-builder-pro] partial: Fallen angel, lower guardian, bile demon and winged fire demon: own bodies, own goals, shots, rolled melee, own sounds and experience. Code complete and compiled; partial only because the ten level 3/4 scenarios have not been played. The logging calls are in the hooks' lib.rs.
Files: mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/demon.rs, mods/blood_magic/hooks/src/glue/demon_render.rs, mods/blood_magic/src/demon/mobs_a.rs, mods/blood_magic/src/demon/stats.rs, mods/blood_magic/content/data/blood_magic/horizon/entity_type/fallen_angel.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/lower_guardian.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/bile_demon.json, mods/blood_magic/content/data/blood_magic/horizon/entity_type/winged_fire_demon.json, planning/mods/blood_magic.md, planning/mods/blood_magic.parts/demons.md
Compiled: hooks-cargo clippy, domain cargo test and clippy clean; contract-check 0 problems; check-mods OK, logging warning gone. Nothing was run in a game. UNPLAYED scenarios: fallen_angel spawns with its untamed health; fallen_angel leaves a player alone until the player hits it, then hurts the player; lower_guardian spawns with its untamed health; lower_guardian leaves a player alone until the player hits it, then hurts the player; bile_demon spawns with its untamed health; bile_demon tamed with a weak blood orb attacks what its owner hits; bile_demon leaves a player alone until the player hits it, then hurts the player; winged_fire_demon spawns with its untamed health; winged_fire_demon tamed with a weak blood orb attacks what its owner hits; winged_fire_demon leaves a player alone until the player hits it, then hurts the player. Unproven until played: replacing the husk body's goals in entity_join_level (a refused goal is logged as an error), the sound swap in play_level_sound_at_position, the four bodies' look, both shots. Known gap report was out of date: glue/demon.rs register() already declares max_health, movement_speed and attack_damage for every demon in stats.rs, so no mob lacks declare_entity_attributes. The four now also declare armor 0, follow_range 16 and spawn_reinforcements 0; the others still inherit those three from their husk or vex template. Found wrong and fixed: the four had no renderer (drawn as a vanilla husk or vex); the outline said the winged fire demon flies, but the flag it read is fire immunity, so it is a walker on the husk template now. Shared with other demons in demon_render.rs: all bodies now tint red when hurt and fall over when dying. Limits: the iron golem punch sound plays at the victim and only for a blow that lands; the shot starts 1.42 up, not 1.34; the alert to same-kind mobs relies on the engine's HurtByTarget alert.
