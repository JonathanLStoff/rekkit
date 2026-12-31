---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:entities-tests-placed-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): dynamite, cannon ball, cannon, dummy

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec. The four entity ids are also item ids: these files hold both, so write `for` on the scenarios and leave the item's fields (sprite, max_stack, use) to the items pass. Cannon: load, wait 101 ticks, get on, press jump, and expect the blocks 10 or more away broken; empty, expect nothing; break it with a hand, a hit every 2 ticks because the damage sum decays (the cannon) and with a diamond sword (loot). Dummy: 60 hits by hand leave it standing; /damage without an attacker 50 in all breaks it. Dynamite: a dispenser's fuse is 20 to 49 ticks, so look after 60; in water expect no block broken. Block damage off needs the setting changed before the world loads. Done: every outline attribute of these ids has a scenario at its level.

Size: ~180k tokens.
Covers: dynamite, cannon_ball, cannon, training_dummy, explosions_knockback
Read first: spec Dynamite entity, Cannon ball entity, Cannon: loading and firing, Cannon: riding and aiming, Cannon: damage, drops and movement, Training dummy entity, Mod explosion
Files: planning/mods/balkons_weaponmod.contract_b/dynamite.json, planning/mods/balkons_weaponmod.contract_b/cannon_ball.json, planning/mods/balkons_weaponmod.contract_b/cannon.json, planning/mods/balkons_weaponmod.contract_b/training_dummy.json, planning/mods/balkons_weaponmod.contract_b/explosions_knockback.json

## Comments

### 2026-12-30T02:38:03Z · @test-smith

[test-smith] done: Writer B contracts from the Java: dynamite 23 scenarios, cannon 38, cannon_ball 15, training_dummy 27, explosions_knockback 4. Every outline attribute has a scenario at its level. None has been played in a game.
Files: planning/mods/balkons_weaponmod.contract_b/dynamite.json, planning/mods/balkons_weaponmod.contract_b/cannon.json, planning/mods/balkons_weaponmod.contract_b/cannon_ball.json, planning/mods/balkons_weaponmod.contract_b/training_dummy.json, planning/mods/balkons_weaponmod.contract_b/explosions_knockback.json
Settings: the original's keys in a table named after its file, weaponmod.cannon-block-damage and weaponmod.dynamite-block-damage (the table name is a choice; the original file is flat).
Spec corrections (planning/mods/balkons_weaponmod.md): line 403: dynamite is never marked as a player's, so it is never picked up; a dud lies 800 ticks, also a thrown one (the outline attribute says the opposite). Line 408: the ball starts 1.4 above the cannon's foot (centre 0.5 + 1.0 - 0.1) and 0.16 to the side, then 1.2 along the look. Line 410: the blast is centred on the place before the tick it hit in, backed off 0.05, not on the hit point. Lines 431 and 452: the fall is counted twice (own counter plus vanilla's): cannon breaks from more than 5.5 blocks, dummy loses about 2 a block. Line 569: a throw in creative leaves the stack as it was (vanilla right-click restores it).
From memory, not in the decompiled tree: vanilla's half of the double fall count, the creative restore, eye height 1.62.
Scenarios that take a side: dynamite 'a player's own stuck one is not picked up', 'a dud lies 800 ticks', 'a throw in creative leaves the stack'; cannon 'outlives a fall of 5 blocks', 'reloaded while loading' and dummy 'still worn after a reload' (policy: lost saves are fixed), 'lightning breaks it' (Q-E3).
Not covered: 5 power from a powered cannon (reachable only by saved data), 3 in 10 block drops, sounds, the rider's own projectiles ignored by his cannon, the 0 to 7 leather's odds, pushing of creatures.
Known engine gap: hits, blasts and lightning on the cannon and the dummy may not reach them.

## Resolution

### 2026-12-30T02:38:04Z · @conductor

Writer B contracts from the Java: dynamite 23 scenarios, cannon 38, cannon_ball 15, training_dummy 27, explosions_knockback 4. Every outline attribute has a scenario at its level. None has been played
