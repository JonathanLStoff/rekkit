---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-spears-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): spears

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Throw: the hand is empty, one balkons_weaponmod:spear entity near. The flying spear itself is in the entities part's spear.json: do not test its hit again. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_spear, stone_spear, iron_spear, diamond_spear, golden_spear, spears
Read first: spec Melee: hits, wear and blocking, Throwing spears, knives and javelins, Weapon knockback
Files: planning/mods/balkons_weaponmod.contract_b/wooden_spear.json, planning/mods/balkons_weaponmod.contract_b/stone_spear.json, planning/mods/balkons_weaponmod.contract_b/iron_spear.json, planning/mods/balkons_weaponmod.contract_b/diamond_spear.json, planning/mods/balkons_weaponmod.contract_b/golden_spear.json, planning/mods/balkons_weaponmod.contract_b/spears.json

## Comments

### 2026-12-30T02:35:43Z · @test-smith

[test-smith] done: Writer B contracts for the five spear items (5 scenarios each) and the spears feature (3): 28 scenarios, every outline attribute covered. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/wooden_spear.json, planning/mods/balkons_weaponmod.contract_b/stone_spear.json, planning/mods/balkons_weaponmod.contract_b/iron_spear.json, planning/mods/balkons_weaponmod.contract_b/diamond_spear.json, planning/mods/balkons_weaponmod.contract_b/golden_spear.json, planning/mods/balkons_weaponmod.contract_b/spears.json
INDEPENDENCE: writer A's files were not opened, but one grep for setting examples used the glob planning/mods/*.contract*/*.json and so matched writer A's folder. It printed the file names cannon_ball, dynamite, explosions_knockback and spears with the bare text '"settings": {' and '"settings": null'. No key, number, step or scenario was shown. So B knew A's spears.json uses the settings step; that agreement is not independent. The later survey script skipped A's folder.
FROM THE JAVA: durability = int(0 + uses * 1.0); damage = int(3 + bonus * 2.0); push 0.2, gold +0.2 = 0.4; a hit wears 1, a mined block 0; mining speed 1.0 on every block; stack 1; no reach or swing change in the spear or its base class; enchantability is the material's; not among the dispenser's handled items, so vanilla's drop; no setting changes that. can-throw-spear off: right-click starts the 72000 tick held use of the base weapon.
FROM MEMORY (vanilla 1.2.5, not in the tree): uses 59/131/250/1561/32; damage bonus 0/1/2/3/0; enchantability 15/5/14/10/22; that the held use action is the sword's block and that it takes (1 + damage) >> 1; that a hit's push runs after vanilla's own knockback, so it is the final speed; that a recipe naming planks takes any kind; that an unhandled dispenser item is dropped.
SIDES TAKEN / FLAGS: (1) the five recipe scenarios depend on the open question about vanilla's own spears (Q2, Q-O1). (2) 'changes neither reach nor swing speed' follows Q-O4 (player's default speed kept). (3) the block scenario expects 10 halved to 5 (within 1.1), front and back, as 1.2.5 ignores direction. No scenario is at exactly the maximum wear and none takes the side of a bug.
SETTINGS: weaponmod.can-throw-spear (table weaponmod, from weaponmod.properties).
Two kinds of scenario have empty covers because no outline attribute names them: reach and swing speed (each item), dispenser (spears). The enchanting table is not tested.
contract-check stays at 185, but it reads only writer A's folder; the B files were checked through a scratch copy with --contract: only 'in the contract, not in the port'.

## Resolution

### 2026-12-30T02:35:43Z · @conductor

Writer B contracts for the five spear items (5 scenarios each) and the spears feature (3): 28 scenarios, every outline attribute covered. Shape checked only; no scenario has been played.
