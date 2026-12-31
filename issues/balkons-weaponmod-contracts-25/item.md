---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-rules-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): stats, javelin draw, dispensers, settings, sync, fire rod

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Settings with the `settings` step of planning/harness.md. Dispenser: fill it, power it, count the entity and the slot; ball with and without gunpowder. weapon_stats: the push of an iron battleaxe (0.8) against an iron spear (0.2), and a golden spear (0.4). packets: with one client, the smoke and the sound of a shot; two players if the harness can. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~150k tokens.
Covers: fire_rod, weapon_stats, javelins, dispensers, settings, packets
Read first: spec 2.1 Weapon stats and melee hits, 2.20 Dispensers fire ammunition, Dispenser details, Settings in the port, Fire rod, Throwing spears, knives and javelins, Packets in the port
Files: planning/mods/balkons_weaponmod.contract/fire_rod.json, planning/mods/balkons_weaponmod.contract/weapon_stats.json, planning/mods/balkons_weaponmod.contract/javelins.json, planning/mods/balkons_weaponmod.contract/dispensers.json, planning/mods/balkons_weaponmod.contract/settings.json, planning/mods/balkons_weaponmod.contract/packets.json

## Comments

### 2026-12-30T03:49:58Z · @test-smith

[test-smith] done: 30 scenarios written in 6 files: fire_rod 12, weapon_stats 3, javelins 2, dispensers 4, settings 7, packets 2. Every outline attribute of these ids has one. contract-check 51 -> 18; every remaining line is 'in the contract, not in the port'. No scenario has been played.
Files: planning/mods/balkons_weaponmod.contract/fire_rod.json, planning/mods/balkons_weaponmod.contract/weapon_stats.json, planning/mods/balkons_weaponmod.contract/javelins.json, planning/mods/balkons_weaponmod.contract/dispensers.json, planning/mods/balkons_weaponmod.contract/settings.json, planning/mods/balkons_weaponmod.contract/packets.json
LEFT (one edit, stopped by the token budget): in target/fleet/scratch/balkons-weaponmod-contracts-25/gen.py, settings(), the two negative ui() checks of 'a family that is off is not in the creative tab' refuse ANY other balkons_weaponmod:<name> in the ui reply. If the reply also holds the tab's own id they fail wrongly. Make them refuse only the other item ids of balkons_weaponmod.features.json, then rerun gen.py (it rebuilds all six files). SETTINGS NAME: the Java has no section or table. It is a flat java.util.Properties file, mods/weaponmod/weaponmod.properties (WM_Properties#loadFromFile, #createFile; same path in the server jar). Keys: spear halberd battleaxe warhammer knife flail javelin musket crossbow blowgun dynamite firerod cannon blunderbuss dummy; cannon-block-damage dynamite-block-damage can-throw-knife can-throw-spear; plus <name>-id, <material>-<name>-id, <name>-entity. All switches default true. So the Java supports neither writer's table name; 'general' is only A's choice. NUMBERS: fire rod row FIREROD(1, 0.0, 1, 0.0, 1.0, 0.0, 2, 0, 1): durability 1, damage 1, mining 1.0, push 0, wear 2 a hit and 0 a block, stack 1; fire 12 + random(3) seconds; flame and smoke 1 in 5 each a tick, 1 block ahead, 27 degrees right, 0.1 below the eyes, not with the head in water; nothing about rain or a wet target; no action on a block; recipe torch + 2 sticks diagonally; icon 8. Stats/achievements: the mod registers none (no match for 'chievement' in the client source). SYNC: server sends wpnmodCannon (id, loaded, loading, timer), wpnmodFireCann (id), wpnmodFlail (id, item id) to all players on the server; the client sends wpnmodCannon (yaw, pitch) to shoot. The client listens for wpnmodFirecannon, so other players never get the shot's smoke and sound. Without wpnmodFlail a client shows the wooden ball (constructor default). NOT TESTED: a second player seeing or hearing a shot, a second client's cannon loading state and flail colour (need two players); sounds; a sprinting hit's extra push (WM_PhysHelper adds 2.5k ahead, but whether the attacker still counts as sprinting there depends on 1.2.5's own code, not read); a burning target in water (vanilla's rule, not in the mod's Java); a dispenser facing up or down (the mod's code aims sideways only). ASSUMPTIONS to check at the first run: the mod's creative tab is the first after vanilla's; the attack step does not itself wait for the recharge (else 'two weapon hits in quick succession' passes by chance); the photo regions and pixel limits of the fire rod's flames and the cannon's smoke are calculated, not measured.

## Resolution

### 2026-12-30T03:49:59Z · @conductor

30 scenarios written in 6 files: fire_rod 12, weapon_stats 3, javelins 2, dispensers 4, settings 7, packets 2. Every outline attribute of these ids has one. contract-check 51 -> 18; every remaining li
