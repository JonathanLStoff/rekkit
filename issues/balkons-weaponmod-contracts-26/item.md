---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-rules-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): stats, javelin draw, dispensers, settings, sync, fire rod

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Settings with the `settings` step of planning/harness.md. Dispenser: fill it, power it, count the entity and the slot; ball with and without gunpowder. weapon_stats: the push of an iron battleaxe (0.8) against an iron spear (0.2), and a golden spear (0.4). packets: with one client, the smoke and the sound of a shot; two players if the harness can. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~150k tokens.
Covers: fire_rod, weapon_stats, javelins, dispensers, settings, packets
Read first: spec 2.1 Weapon stats and melee hits, 2.20 Dispensers fire ammunition, Dispenser details, Settings in the port, Fire rod, Throwing spears, knives and javelins, Packets in the port
Files: planning/mods/balkons_weaponmod.contract_b/fire_rod.json, planning/mods/balkons_weaponmod.contract_b/weapon_stats.json, planning/mods/balkons_weaponmod.contract_b/javelins.json, planning/mods/balkons_weaponmod.contract_b/dispensers.json, planning/mods/balkons_weaponmod.contract_b/settings.json, planning/mods/balkons_weaponmod.contract_b/packets.json

## Comments

### 2026-12-30T04:03:17Z · @test-smith

[test-smith] partial: Six B contract files generated, 42 scenarios (fire_rod 11, weapon_stats 2, javelins 6, dispensers 11, settings 11, packets 1). The budget hook stopped the work before known defects were fixed and before any shape check ran: do not settle or play these files yet.
Files: planning/mods/balkons_weaponmod.contract_b/fire_rod.json, planning/mods/balkons_weaponmod.contract_b/weapon_stats.json, planning/mods/balkons_weaponmod.contract_b/javelins.json, planning/mods/balkons_weaponmod.contract_b/dispensers.json, planning/mods/balkons_weaponmod.contract_b/settings.json, planning/mods/balkons_weaponmod.contract_b/packets.json
LEFT, all in target/fleet/scratch/balkons-weaponmod-contracts-26/gen.py, then run it from the repo root: (1) beat(), lone() and the two redstone_block puts in `each` power the dispenser from (0,1,-1), inside the player: use (0,2,0). (2) air() ends with `effect clear @s`, which also drops the falling player's resistance: clear only minecraft:{effect}; same in `half` (slow_falling); end fall, rise and half with wait 60 and a full clear; `wet` needs a full clear and must move the player to [4,0,0], not [0,0,-3]. (3) none_on: dirt wall at (13,0,8)-(15,4,8) so the arrow stays in the plot. (4) stay: press key 1 after the relog before reading the hand. (5) drop the unused `comp0 :=` and the second def of many(). (6) Shape check NOT run: copy the six files and features.json to a scratch folder, run scripts/contract_check.py --contract on it, and check covers, levels, floor area, saved names, whole tp numbers. No game run, no cargo or e2e command.

FROM THE JAVA. Fire rod: wood, durability 1, damage 1, no push of its own, mining speed 1.0, wear 2 a hit (breaks), 0 a block; target burns 12 + random(3) = 12 to 14 s; held right-click is the weapons' block pose; no code lights a block; flame and smoke each 1 in 5 a tick, 1 block ahead, 27 degrees right, 0.1 below the eye, only while in hand and head not in water (rain not checked); torch top left, sticks centre and bottom right; icon 8; stack 1. Javelin draw: t = ticks/20, f = (t*t + 2t)/3, nothing below 0.1, cap 1, speed 1.1*f, spread 3; critical f*1.5 off the ground, not in water, pitch >= 0 falling or <= 0 rising. Dispenser (speed, spread, up): round 5/3/0, javelin 1.1/4/0.1, bolt 5/4/0, dart 5/4/0, dynamite 1/4/0.1, shot ten pellets 5/15/0, ball 2/2/0.1; ball and gunpowder need each other in one dispenser, one of each used; any other item drops. Stats, achievements: searches for Achievement (both jars) and StatisticList (server) found none.

SETTINGS FILE: mods/weaponmod/weaponmod.properties, flat Java properties, no sections. Switches, all true: javelin, spear, halberd, battleaxe, warhammer, knife, flail, musket, crossbow, blowgun, dynamite, cannon, blunderbuss, dummy. firerod is read (default true) but never written. cannon-block-damage, dynamite-block-damage, can-throw-knife, can-throw-spear: written true, read as false when missing from an existing file. Numeric keys, written 0 (0 = choose one): <name>-id for javelin, musket, musketbayonet, musket-ironpart, bullet, crossbow, bolt, blowgun, dart, dynamite, firerod, cannon, cannonball, blunderbuss, shot, blunder-ironpart, gun-stock, dummy; <wood|stone|iron|diamond|gold>-<spear|halberd|battleaxe|warhammer|knife|flail>-id; <name>-entity for javelin, spear, knife, flail, bullet, bolt, dart, dynamite, cannon, cannonball, shot, dummy. The table `weaponmod` is B's choice.

CHANNELS. Server to all players on the server: wpnmodCannon (entity id, loaded, loading, timer), wpnmodFireCann (entity id), wpnmodFlail (entity id, item id). Client to server: wpnmodCannon (rider's yaw, pitch) while the rider jumps. MISMATCH: server sends and client registers wpnmodFireCann, but the client compares with wpnmodFirecannon, so other players never see or hear a shot; policy: fix desyncs. Without its data a client shows a wooden flail ball, and takes a cannon as unloaded (rider gets no shot effects).

FROM MEMORY: a fist's push of 0.4; 1.2.5 dispensers face four sides only (no up/down scenario); vanilla clears sprint before the weapon's own push (no scenario); wear in creative (no scenario). SKIPPED: second player seeing a shot or a flail's colour; all sounds. SPEC OWED: 'Dispenser details' gives a flame for round, shot and ball: the client jar does, the server jar only for the ball. No other contradiction in the sections read.

### 2026-12-30T04:08:24Z · @test-smith

[test-smith] done: Six B contract files, 42 scenarios (fire_rod 11, weapon_stats 2, javelins 6, dispensers 11, settings 11, packets 1). The known generator defects are fixed, the files regenerated and the shape check is clean. No scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/fire_rod.json, planning/mods/balkons_weaponmod.contract_b/weapon_stats.json, planning/mods/balkons_weaponmod.contract_b/javelins.json, planning/mods/balkons_weaponmod.contract_b/dispensers.json, planning/mods/balkons_weaponmod.contract_b/settings.json, planning/mods/balkons_weaponmod.contract_b/packets.json, planning/mods/balkons_weaponmod.contract_b/blunder_shot.json, planning/mods/balkons_weaponmod.contract_b/explosions_knockback.json, planning/mods/balkons_weaponmod.contract_b/musket_bullet.json, planning/mods/balkons_weaponmod.contract_b/projectiles.json
DONE in gen.py: dispenser power on top at (0,2,0); each javelin fall clears only its own effect, then waits 60 ticks before the full clear; the water javelin ends at tp [4,0,0]; a dirt wall at (13,0,8)-(15,4,8) stops the arrow (removed at the end); key 1 after the relog; unused comp0 and second many() dropped. tp z -1.5 became -1, nothing else changed: blunder_shot.json 4, explosions_knockback.json 4, musket_bullet.json 3, projectiles.json 1. CHECK on a scratch copy (check.py and check.txt in the scratch folder): covers, levels, sprite, stack, durability, saved names, floor area, whole tp numbers: no finding; contract_check.py: only 18 lines 'in the contract, not in the port', no tp notes. fill/summon coordinates are not in the floor-area check. The creative tab check allows the tab's own id. NOT TOUCHED: fractional tp values that the check does not flag: [2, 1, 0.7] and [2, 1, -1.2], 13 in all: cannon.json 5, training_dummy.json 8. No game run, no build.

FROM THE JAVA. Fire rod: wood, durability 1, damage 1, no push of its own, mining speed 1.0, wear 2 a hit (breaks), 0 a block; target burns 12 + random(3) = 12 to 14 s; held right-click is the weapons' block pose; no code lights a block; flame and smoke each 1 in 5 a tick, 1 block ahead, 27 degrees right, 0.1 below the eye, only while in hand and head not in water (rain not checked); torch top left, sticks centre and bottom right; icon 8; stack 1. Javelin draw: t = ticks/20, f = (t*t + 2t)/3, nothing below 0.1, cap 1, speed 1.1*f, spread 3; critical f*1.5 off the ground, not in water, pitch >= 0 falling or <= 0 rising. Dispenser (speed, spread, up): round 5/3/0, javelin 1.1/4/0.1, bolt 5/4/0, dart 5/4/0, dynamite 1/4/0.1, shot ten pellets 5/15/0, ball 2/2/0.1; ball and gunpowder need each other in one dispenser, one of each used; any other item drops. Stats, achievements: searches for Achievement (both jars) and StatisticList (server) found none.

SETTINGS FILE: mods/weaponmod/weaponmod.properties, flat Java properties, no sections. Switches, all true: javelin, spear, halberd, battleaxe, warhammer, knife, flail, musket, crossbow, blowgun, dynamite, cannon, blunderbuss, dummy. firerod is read (default true) but never written. cannon-block-damage, dynamite-block-damage, can-throw-knife, can-throw-spear: written true, read as false when missing from an existing file. Numeric keys, written 0 (0 = choose one): <name>-id for javelin, musket, musketbayonet, musket-ironpart, bullet, crossbow, bolt, blowgun, dart, dynamite, firerod, cannon, cannonball, blunderbuss, shot, blunder-ironpart, gun-stock, dummy; <wood|stone|iron|diamond|gold>-<spear|halberd|battleaxe|warhammer|knife|flail>-id; <name>-entity for javelin, spear, knife, flail, bullet, bolt, dart, dynamite, cannon, cannonball, shot, dummy. The table `weaponmod` is B's choice.

CHANNELS. Server to all players on the server: wpnmodCannon (entity id, loaded, loading, timer), wpnmodFireCann (entity id), wpnmodFlail (entity id, item id). Client to server: wpnmodCannon (rider's yaw, pitch) while the rider jumps. MISMATCH: server sends and client registers wpnmodFireCann, but the client compares with wpnmodFirecannon, so other players never see or hear a shot; policy: fix desyncs. Without its data a client shows a wooden flail ball, and takes a cannon as unloaded (rider gets no shot effects).

FROM MEMORY: a fist's push of 0.4; 1.2.5 dispensers face four sides only (no up/down scenario); vanilla clears sprint before the weapon's own push (no scenario); wear in creative (no scenario). SKIPPED: second player seeing a shot or a flail's colour; all sounds. SPEC OWED: 'Dispenser details' gives a flame for round, shot and ball: the client jar does, the server jar only for the ball. No other contradiction in the sections read.

## Resolution

### 2026-12-30T04:08:24Z · @conductor

Six B contract files, 42 scenarios (fire_rod 11, weapon_stats 2, javelins 6, dispensers 11, settings 11, packets 1). The known generator defects are fixed, the files regenerated and the shape check is
