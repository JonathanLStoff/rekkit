---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:other-test-thrown
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts (contract): thrown damage, thrown creepers, lightning, zombies

Write planning/mods/gravrust_gun.contract/<name>.json for thrown_damage, thrown_creepers, lightning_supercharge, zombie_gun: a scenario at its level for every attribute, expectations from the Java. Set tick rate 20. Hold a mob in the air before throwing: one that touches the ground when launched never joins the thrown list. Damage: read Health of the one hit before and after, a mob with much health and no armour. Creepers: throw at an obsidian wall, count dirt placed in the blast's reach with mobGriefing true and false, wait for the blast to end. Lightning: `summon lightning_bolt` 2 and 6 blocks away, the player with resistance; count both guns in the inventory. Zombies act on 0.8% of ticks: a persistent zombie with the gun in its main hand beside mobs or blocks, a high tick rate for the wait, and an outcome that must have happened by then (chance of a miss below one in a thousand, worked out in the text). The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; use (right mouse) and attack (left mouse) through the `key` step, aimed with `look`. /kill and /tp do nothing to gravrust_gun:block: let it land. Done: the files parse and every attribute the outline gives these features is in some scenario's covers.

Size: ~150k tokens.
Covers: thrown_damage, thrown_creepers, lightning_supercharge, zombie_gun
Read first: spec Thrown things, Lightning and the gun, Zombies with a gun
Java: TickHandlerServer#worldTick, TickHandlerServer:111-219
Files: planning/mods/gravrust_gun.contract/thrown_damage.json, planning/mods/gravrust_gun.contract/thrown_creepers.json, planning/mods/gravrust_gun.contract/lightning_supercharge.json, planning/mods/gravrust_gun.contract/zombie_gun.json

## Comments

### 2026-12-28T16:36:18Z · @test-smith

[test-smith] done: Contract files for thrown_damage, thrown_creepers, lightning_supercharge and zombie_gun: 14 scenarios, every outlined attribute covered. None played in game yet; the e2e dry run stops on the creative tab, not on these files.
Files: planning/mods/gravrust_gun.contract/thrown_damage.json, planning/mods/gravrust_gun.contract/thrown_creepers.json, planning/mods/gravrust_gun.contract/lightning_supercharge.json, planning/mods/gravrust_gun.contract/zombie_gun.json
STATUS: done. TESTS: 14 scenarios added (thrown_damage 5, thrown_creepers 4, lightning_supercharge 2, zombie_gun 3), not played: the port does not exist yet. The files parse, every attribute is in a covers, every value used is saved first. cargo test passes (nothing of this ticket is in it). e2e-gen: nothing new. E2E: dry-run FAIL, before it reaches the scenarios: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which the port does not register yet; contract-check likewise reports only the two missing gun items. UNTESTED: a gun in the off hand struck by lightning (the original had no off hand; the port includes it by decision); the doubled radius of a powered creeper; creeperExplosion 0 and 1; husks and other zombie subclasses; a zombie with the supercharged gun; the held thing's facing. None is an outlined attribute. CHOICES: clicks use ctl mouse left/right, as the sibling contracts do, not the key step the ticket names. The zombies are NoAI with a fixed look so the odds can be worked out: the port's zombie hook must run for them too. The zombie waits use tick sprint n then wait n+5, as other mods' contracts do; if wait is not in game ticks, those are the ones to look at first. Chance of a false failure: lift 0.00008, throw 0.00007, stone 0.0000005.

### 2026-12-28T16:36:19Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:45:29Z · @conductor

Done; closed by hand (the filing's trailing-space bug, fixed in b0279fe5).
