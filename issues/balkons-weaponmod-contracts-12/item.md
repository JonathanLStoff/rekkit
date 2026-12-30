---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-battleaxes-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): battleaxes

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Block: the same mob or damage hit with and without the raised axe, half as much. Logs against planks for the speed. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_battleaxe, stone_battleaxe, iron_battleaxe, diamond_battleaxe, golden_battleaxe, battleaxes
Read first: spec Melee: hits, wear and blocking, Melee: mining
Files: planning/mods/balkons_weaponmod.contract_b/wooden_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/stone_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/iron_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/diamond_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/golden_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/battleaxes.json

## Comments

### 2026-12-30T02:44:57Z · @test-smith

[test-smith] done: Writer B contracts for the five battleaxe items (5 scenarios each) and the battleaxes feature (7): 32 scenarios, every outline attribute covered. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/wooden_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/stone_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/iron_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/diamond_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/golden_battleaxe.json, planning/mods/balkons_weaponmod.contract_b/battleaxes.json
INDEPENDENCE: writer A's folder, reports and scratch were not opened, listed or searched.
FROM THE JAVA: durability = uses * 0.7 in float, cut to int; damage = int(6 + bonus * 2), nothing of it ignores armour; push 0.8, gold +0.2 = 1.0, the target stopped first, 0.4 up and never more than 0.4; a sprinting player adds 2.5 times the push ahead; a hit wears 1, a mined block 2, with no hardness test; mining speed 3.0 on the log block only (by block id, so planks are not included), 1.5 on every other block, the same for all materials; right tool for logs only; right-click is a 72000 tick held use, no setting alters it; no reach or swing code; the dispenser leaves it to vanilla; setting battleaxe=false registers neither the items nor the recipes.
FROM MEMORY (vanilla 1.2.5, not in the tree): uses 59/131/250/1561/32; bonus 0/1/2/3/0; enchantability 15/5/14/10/22; that the held use is the sword's block, half damage; that blocks breaking at once call the wear method; that the push runs after vanilla's own; that planks in a recipe means any kind; that an unhandled dispenser item is dropped; that a tool's speed is ignored on a block it cannot harvest.
SIDES TAKEN / FLAGS: (1) 'changes neither reach nor swing speed' (five) follows Q-O4. (2) 'none can be enchanted at a table' follows the spec's proposal, no enchantable component. (3) 'with battleaxe off ...' (two) follow 'Settings in the port' (items stay registered, no recipe, no use); the recipe one runs /reload after the switch, so a port that reads it only at launch fails it: a person or the hook engineer decides. (4) only 1.2.5's four log kinds are tested; later logs and nether stems are open. (5) stone's mining time is not tested, 1.2.5 and 26.4.1 differ there. None takes the side of a bug and none is near maximum wear.
SETTINGS: weaponmod.battleaxe.
NOT TESTED: the sprinting push. Seven kinds of scenario have empty covers: no outline attribute names them.
The B files were checked through a scratch copy with --contract: only 'in the contract, not in the port'.

## Resolution

### 2026-12-30T02:44:57Z · @conductor

Writer B contracts for the five battleaxe items (5 scenarios each) and the battleaxes feature (7): 32 scenarios, every outline attribute covered. Shape checked only; no scenario has been played.
