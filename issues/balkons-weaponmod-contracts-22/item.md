---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-shooters-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): blunderbuss, crossbow, blowgun and their ammunition

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Ten blunder_shot entities a shot. Crossbow: photo of the loaded and unloaded sprite, a second crossbow stays unloaded. Blowgun: a tap keeps the dart. The entities are in blunder_shot.json, crossbow_bolt.json and blowgun_dart.json. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~150k tokens.
Covers: blunderbuss, blunderbuss_shot, blunderbuss_barrel, crossbow, blowgun, poisonous_dart
Read first: spec Guns: musket, bayonet, blunderbuss, Crossbow and blowgun, Reloading, Dispenser details
Files: planning/mods/balkons_weaponmod.contract_b/blunderbuss.json, planning/mods/balkons_weaponmod.contract_b/blunderbuss_shot.json, planning/mods/balkons_weaponmod.contract_b/blunderbuss_barrel.json, planning/mods/balkons_weaponmod.contract_b/crossbow.json, planning/mods/balkons_weaponmod.contract_b/blowgun.json, planning/mods/balkons_weaponmod.contract_b/poisonous_dart.json

## Comments

### 2026-12-30T03:50:55Z · @test-smith

[test-smith] done: Writer B contracts: blunderbuss (17), blunderbuss_shot (6), blunderbuss_barrel (2), crossbow (13), blowgun (11), poisonous_dart (6): 55 scenarios; every item and feature attribute of these ids covered at its level. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/blunderbuss.json, planning/mods/balkons_weaponmod.contract_b/blunderbuss_shot.json, planning/mods/balkons_weaponmod.contract_b/blunderbuss_barrel.json, planning/mods/balkons_weaponmod.contract_b/crossbow.json, planning/mods/balkons_weaponmod.contract_b/blowgun.json, planning/mods/balkons_weaponmod.contract_b/poisonous_dart.json
INDEPENDENCE: writer A's folder, reports, progress and scratch were not opened, listed or searched.
FROM THE JAVA. Blunderbuss: iron material on row MUSKET: durability 250, damage 1, push 0, speed 1, wear 0 a hit and 0 a block. Crossbow and blowgun: no material, row NONE: durability 0, damage 1, push 0, speed 1. RELOAD: one step each: 20, 20, 10 ticks. SHOT, blunderbuss: ten pellets, speed 5, deviation 15 always (aim time not read), 4 wear; damage + 4 <= 250: sound, smoke, kick, unloaded; past it the pellets fly, nothing else, the gun breaks; kick 0.2 back and 25 degrees up, sneaking 0.1 and 17.5. Crossbow: speed 4, deviation 0.5 / f, f = min((t^2 + 2t) / 3, 1) / 3 + 0.02, so 25 at once and 1.42 after 20 ticks; view up 8, sneaking 4, no push, no wear. Blowgun: f = min((t^2 + 2t) / 3, 1), below 0.1 no shot, so 3 ticks is the shortest draw; the gun passes 1.5 f and the dart's constructor doubles it: speed 3 f, 0.32 at 3 ticks, 3 from 20 ticks on, deviation 1; no kick, no wear. Every gun: the round is taken at the release. Pellet damage 25 less the distance to the target's feet, 1 to 20. One kind of dart only: 1 damage, Poison I and Slowness I for 160 ticks (its scenarios are in blowgun_dart.json). RECIPES: section 7 matches the Java for all seven. DISPENSER: shot ten pellets at 5 / 15, bolt and dart at 5 / 4, no upward part; guns and barrel drop. SETTINGS: blunderbuss, crossbow, blowgun, each for its gun, ammunition and barrel; the stock is in gun_stock.json. Icons 37, 39, 38, 53 (54 loaded), 69, 70.
FROM MEMORY (vanilla 1.2.5, not in the tree): iron's 250 uses; an item breaks when its wear PASSES the maximum; the bare hand's push 0.4; floor friction 0.546; an unhandled dispenser item drops; planks of any kind; no table offer for these classes; the next click of a held button comes at most 4 ticks after a use ends.
SIDES TAKEN: (1) A draw under 3 ticks keeps the dart: this ticket, the outline and the spec say so; the Java loses the dart and leaves the gun loaded. The policy file does not name it: its fix list has crashes, corruption and dupes, and it says to leave classic Balkon's WeaponMod behaviour as it was, so read strictly it would lose the dart. The scenario follows the ticket, not that reading. (2) The loaded sprite and the load belong to the stack (outline, spec); in the Java the sprite is one field for all crossbows. (3) The load survives a relog, as in reloading.json. (4) 'exactly 250 leaves the gun' follows 1.2.5's break rule, as for the musket. (5) With a family off its items stay and do nothing, and a dispenser drops its ammunition: spec's fix, the Java crashes there.
SPEC LINES OWED: 'Crossbow and blowgun' (561-567): 'the dart's speed is 1.5 * f' is wrong, it is 3 * f. The same section leaves out the crossbow shot's pitch, 1 / (random * 0.4 + 0.8), and the blowgun's loaded sound (random.click 0.8, pitch 1 / (random * 0.4 + 0.4), and a swing). 2.20 and 'Dispenser details': in the Java only the cannon ball has a flame, not the round or the shot, and the dispensed shot's sound is random.explode, not the gun's random.old_explode. 'Reloading' line 545: about 21 and 11 ticks, not 24 and 14 (from memory of vanilla; scenarios hold 32 and 20).
BOLT ITEM: crossbow_bolt.json already has its recipe, ammunition and dispenser scenarios and was not touched. Two scenarios here name the bolt in 'for': 'bolt: with crossbow off a dispenser drops it as an item' (crossbow.json) and the recipe switches (blunderbuss.json).
NOT TESTED: sounds, smoke, flame, the blowgun's puff, arm swing; the exact 3-tick limit (a press and release within a tick or two must not fire, 4 to 8 ticks must); the dispensed pellets' spread; half damage while reloading per gun (reloading.json has it on the musket); pick-up (entity files).
MAY FAIL BY ITSELF: the tap relies on a press and release falling in one or two ticks at 2 ticks a second; the loaded sprite needs 30 changed pixels in the right half of the belt.
CHECK: contract_check.py on a scratch copy of B's folder: only 'not in the port' for these ids, no lint note on these six files; attributes, levels, sprite, stack, durability, saved names, floor area and whole tp numbers by verify.py. The brief's cargo and e2e commands were not run (the lead's order).

## Resolution

### 2026-12-30T03:50:55Z · @conductor

Writer B contracts: blunderbuss (17), blunderbuss_shot (6), blunderbuss_barrel (2), crossbow (13), blowgun (11), poisonous_dart (6): 55 scenarios; every item and feature attribute of these ids covered
