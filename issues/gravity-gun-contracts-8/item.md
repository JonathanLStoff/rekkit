---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:other-test-b-thrown
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts (contract_b): thrown damage, thrown creepers, lightning, zombies

Write planning/mods/gravrust_gun.contract_b/<name>.json for thrown_damage, thrown_creepers, lightning_supercharge, zombie_gun: a scenario at its level for every attribute, expectations from the Java. Set tick rate 20. Hold a mob in the air before throwing: one that touches the ground when launched never joins the thrown list. Damage: read Health of the one hit before and after, a mob with much health and no armour. Creepers: throw at an obsidian wall, count dirt placed in the blast's reach with mobGriefing true and false, wait for the blast to end. Lightning: `summon lightning_bolt` 2 and 6 blocks away, the player with resistance; count both guns in the inventory. Zombies act on 0.8% of ticks: a persistent zombie with the gun in its main hand beside mobs or blocks, a high tick rate for the wait, and an outcome that must have happened by then (chance of a miss below one in a thousand, worked out in the text). The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; use (right mouse) and attack (left mouse) through the `key` step, aimed with `look`. /kill and /tp do nothing to gravrust_gun:block: let it land. Done: the files parse and every attribute the outline gives these features is in some scenario's covers.

Size: ~150k tokens.
Covers: thrown_damage, thrown_creepers, lightning_supercharge, zombie_gun
Read first: spec Thrown things, Lightning and the gun, Zombies with a gun
Java: TickHandlerServer#worldTick, TickHandlerServer:111-219
Files: planning/mods/gravrust_gun.contract_b/thrown_damage.json, planning/mods/gravrust_gun.contract_b/thrown_creepers.json, planning/mods/gravrust_gun.contract_b/lightning_supercharge.json, planning/mods/gravrust_gun.contract_b/zombie_gun.json

## Comments

### 2026-12-28T16:37:36Z · @test-smith

[test-smith] done: Wrote 12 level 2 scenarios in four contract_b files; every outlined attribute is covered. Not played: the port has no items yet, and the e2e dry run stops on that.
Files: planning/mods/gravrust_gun.contract_b/thrown_damage.json, planning/mods/gravrust_gun.contract_b/thrown_creepers.json, planning/mods/gravrust_gun.contract_b/lightning_supercharge.json, planning/mods/gravrust_gun.contract_b/zombie_gun.json
STATUS: done
TESTS: 12 scenarios added, none played in a game (nothing to play them on yet). The files parse, covers equals the outline's attributes, every value used is saved first. cargo test passes (1 existing test, none added).
E2E: dry-run FAIL, not from these files: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, not yet an item of the mod. It stopped there, so the dry run has not checked these scenarios. e2e-gen: nothing new.
UNTESTED: lightning on a gun in the off hand (the spec's own decision, no Java for it); lightning's reach upwards; powered creepers (radius 6); a zombie with the supercharged gun; the held thing's facing. None is an outlined attribute.
CLICKS: `ctl mouse right|left click`, as the other contract_b files do, not the `key` step the ticket names.
CHECK ON THE FIRST RUN: the zombies have NoAI so that they look straight ahead; the port's tick hook must run for them. The zombie waits are 6 x 400 ticks at tick rate 100 (twice in the dirt scenario); the chance of a miss (4e-6 mobs, 4e-5 dirt) assumes that a wait of n lasts at least n game ticks, which I could not confirm. I did not open planning/mods/gravrust_gun.contract/.

## Resolution

### 2026-12-28T16:37:36Z · @conductor

Wrote 12 level 2 scenarios in four contract_b files; every outlined attribute is covered. Not played: the port has no items yet, and the e2e dry run stops on that.
