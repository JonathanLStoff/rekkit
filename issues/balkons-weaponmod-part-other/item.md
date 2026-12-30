---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod
labels:
- mod:balkons_weaponmod
- role:spec-writer
- step:1
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Spec part: other (after map and entities)

## Description

spec-writer, part mode, LAST: only after balkons-weaponmod-map and balkons-weaponmod-part-entities have reported and make spec-merge MOD=balkons_weaponmod ran. Part list: target/fleet/parts/balkons_weaponmod/other.txt (42 files, 3,644 lines). Must say whether the mod has any block entities, structure/biome/ore gen, mobs, items, blocks, multiblocks. Writes planning/mods/balkons_weaponmod.tickets/other.json.

## Comments

### 2026-12-29T22:49:26Z · @spec-writer

[spec-writer] done: Part other written: 48 items, 48 recipes, settings, dispensers and packets outlined; 48 item contracts (fields); 36 tickets; CHECK=1 has 0 problems (59 before).
Files: planning/mods/balkons_weaponmod.md, planning/mods/balkons_weaponmod.features.json, planning/mods/balkons_weaponmod.parts/other.md, planning/mods/balkons_weaponmod.parts/other.features.json, planning/mods/balkons_weaponmod.tickets/other.json, planning/mods/balkons_weaponmod.tickets/entities.json, planning/mods/balkons_weaponmod.contract/ (48 files)
SPEC: planning/mods/balkons_weaponmod.md
REGISTERED / OUTLINED: items 48/48; recipes 48/48 (shape and count agree); entities 12/12; packet channels 3/3; blocks none; block entities none; GUIs none; HUD none; keys none; commands none; tick handlers none; creative tabs none (the port adds one); fuels, loot, achievements none.
WORLD: no structure gen, no biome gen, no ore gen, no mobs, no multiblocks.
TICKETS: 36, 4130k tokens: other-scaffold, other-sprites, other-tests-spears-a, other-tests-spears-b, other-tests-halberds-a, other-tests-halberds-b, other-tests-battleaxes-a, other-tests-battleaxes-b, other-tests-warhammers-a, other-tests-warhammers-b, other-tests-knives-a, other-tests-knives-b, other-tests-flails-a, other-tests-flails-b, other-tests-muskets-a, other-tests-muskets-b, other-tests-shooters-a, other-tests-shooters-b, other-tests-shared-a, other-tests-shared-b, other-tests-rules-a, other-tests-rules-b, other-content-melee, other-content-rest, other-recipes, other-rules, other-settings, other-melee, other-warhammer, other-thrown, other-flail, other-guns, other-bows, other-dynamite, other-place, other-dispensers
CHECK=1: 53 tickets, sizes, roles, order, shared files and coverage are fine; nothing remains.
CONTRACTS: the 48 files hold the item's fields (sprite, stack, durability, use, held damage). Scenarios are left to the blind test-smith pairs a and b, as the spec-writer role asks. The six shared ids use one file with the entity: other-tests-shared-a/b come after entities-tests-* and add to it.
CHANGED IN entities.json: entities-rules is after other-scaffold, entities-textures after other-sprites; three descriptions say to keep the item fields already in a file.
KEYS USED FROM entities: rules, base, shots, thrown, flail, dynamite, cannon-ride, dummy, models, tests-*.
CORE: TickTimer, XorShift64, HorizonNativeMod; nothing new.
CHOICES to know: loaded state, stab mode and lit fuse kept per stack or player instead of per item; warhammer rest enforced per player on the server; a blowgun tap keeps its dart; an off family keeps its items registered; no attack speed modifier.
OPEN: Q1 licence; Q2/Q-O1 vanilla spears: same names, probably the same recipe grid; Q-O2 vanilla crossbow: name only; Q-O3 random.old_explode has no known 26.4.1 event; Q-O4 attack cooldown; Q-O5 hurt_enemy does not hear hits on players; Q-E2 to Q-E4 from entities.

## Resolution

### 2026-12-29T22:49:26Z · @conductor

Part other written: 48 items, 48 recipes, settings, dispensers and packets outlined; 48 item contracts (fields); 36 tickets; CHECK=1 has 0 problems (59 before).
