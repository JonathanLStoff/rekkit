---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: finish the demon contracts from the values in blood-magic-contracts-16's report

No contract file and no generator was changed: the context budget ran out after the Java reading; gen_contracts_demons.py is stale (would drop later hand-made scenarios and undo sprites/attribute text): make it merge by scenario name before anyone runs it; Replace 'not read' attribute text: all 14 projectiles' L4 (13 'effect on hit not read'), 9 grunt variants' L3 and java class names, winged_fire_demon/small_earth_golem speed, elementals' L3, demon_chest L3; Wrong claims to correct: boulder_fist has no ranged attack (melee 1.2 + leap 0.4); elementals never use their 7/6 melee; Missing scenarios: L4 owner targeting for bile_demon, winged_fire_demon, small_earth_golem; L4 effect on hit for the projectiles; crystal/shard drops; taming; ranged shots; fire immunity; grunt variant hit effects; elemental effects; blood_light_projectile's only scenario summons a minecraft:item_display: it passes on any port, replace it (shot at a block must place a blood light); boulder_fist/shade stats.rs rows claim a holy shot (unused): Java has none
