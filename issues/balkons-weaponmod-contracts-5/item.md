---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:entities-tests-placed-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): dynamite, cannon ball, cannon, dummy

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec. The four entity ids are also item ids: these files hold both, so write `for` on the scenarios and leave the item's fields (sprite, max_stack, use) to the items pass. Cannon: load, wait 101 ticks, get on, press jump, and expect the blocks 10 or more away broken; empty, expect nothing; break it with a hand, a hit every 2 ticks because the damage sum decays (the cannon) and with a diamond sword (loot). Dummy: 60 hits by hand leave it standing; /damage without an attacker 50 in all breaks it. Dynamite: a dispenser's fuse is 20 to 49 ticks, so look after 60; in water expect no block broken. Block damage off needs the setting changed before the world loads. Done: every outline attribute of these ids has a scenario at its level. Files that are already there hold an item's fields of the same id (sprite, max_stack, use): keep them.

Size: ~180k tokens.
Covers: dynamite, cannon_ball, cannon, training_dummy, explosions_knockback
Read first: spec Dynamite entity, Cannon ball entity, Cannon: loading and firing, Cannon: riding and aiming, Cannon: damage, drops and movement, Training dummy entity, Mod explosion
Files: planning/mods/balkons_weaponmod.contract/dynamite.json, planning/mods/balkons_weaponmod.contract/cannon_ball.json, planning/mods/balkons_weaponmod.contract/cannon.json, planning/mods/balkons_weaponmod.contract/training_dummy.json, planning/mods/balkons_weaponmod.contract/explosions_knockback.json

## Comments

### 2026-12-30T02:28:24Z · @test-smith

[test-smith] done: Writer A contracts for dynamite (14 scenarios), cannon_ball (11), cannon (25), training_dummy (16), explosions_knockback (3): every outline attribute (items and entities) is covered at its level. Nothing was run in game.
Files: planning/mods/balkons_weaponmod.contract/dynamite.json, planning/mods/balkons_weaponmod.contract/cannon_ball.json, planning/mods/balkons_weaponmod.contract/cannon.json, planning/mods/balkons_weaponmod.contract/training_dummy.json, planning/mods/balkons_weaponmod.contract/explosions_knockback.json
Java against planning/mods/balkons_weaponmod.md:
Line 405 (Dynamite entity, 'thrown by a player, it can be picked up again, lit or not'): false. The thrown stick is never marked a player's, so nobody can pick it up. Line 404: a dud lies 800 ticks, never 200. The outline's attribute 'picked up from the ground as 1 dynamite when a player threw it' is wrong too; 'thrown dynamite is not picked up' covers it with the opposite expectation. Suggested attribute: 'cannot be picked up, whoever threw it'.
Line 402: a dynamite that meets an entity it does not hurt behaves the same (2 damage tried, motion slowed).
Line 408: the ball starts 1.4 above the cannon's foot (its position is 0.5 up, + 1.0, - 0.1), then 1.2 along the look and 0.16 to the side.
Line 410: the crater is centred where the ball was at the start of the tick it hit in, less 0.05: up to 2 blocks (powered 4) before the wall.
Line 424: the cannon takes the rider's look at once; the half step a tick is only the smoothing of what is drawn.
Line 432: the fall distance counts almost twice (the entity adds the motion, vanilla's move adds it again): a 4 block fall does 16 damage, an 8 block one 32, so it breaks from about 6 blocks, not 11. Vanilla's half is from knowledge of 1.2.5, not from an archive.
Line 453: the same for the dummy: 18 blocks cost about 36, 26 or more break it.
Line 449: 'costs durability, 1 each' reads as 1 a hit; it is the whole amount of the damage.
Possible: line 569, 'creative uses one too': dynamite is thrown inside vanilla's right-click, which in 1.2.5 restored a creative player's stack afterwards (from memory, not read). No scenario depends on it.
Scenarios that take a side on a fix: 'lit dynamite still explodes after a chunk reload' (crash), 'a cannon goes on loading after a chunk reload', 'an arrow from a dispenser does not trouble a cannon' (crash), 'a dummy keeps its wear after a chunk reload' (original mends it to 50; follows the outline's attribute, although the bug policy says Balkon's behaviour stays: a person may want to look).
Assumptions the builder must know: the settings table is called general (general.dynamite-block-damage, general.cannon-block-damage; the spec says 'one table' without a name); the powered cannon is summoned with {Powered:1b}, the original's saved name; riding is read as RootVehicle on the player, so the hidden seat must be a real vehicle.
Known engine gap: /damage, falls, lightning and hits on a mod's own entity do not reach it; those scenarios state the original's behaviour. /kill may not remove a cannon or dummy left by an earlier scenario.
Not covered: 3 in 10 block drops, sounds, snow clearing, pushing of creatures, slow projectiles against the dummy, two riders (needs a second player), the lit state being kept per stack.
contract-check: 205 problems (221 before, on this machine just before the work), none of the file-shape kind on these ids.

## Resolution

### 2026-12-30T02:28:24Z · @conductor

Writer A contracts for dynamite (14 scenarios), cannon_ball (11), cannon (25), training_dummy (16), explosions_knockback (3): every outline attribute (items and entities) is covered at its level. Noth
