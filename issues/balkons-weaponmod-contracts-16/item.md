---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-knives-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): knives

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Cobweb: string drops, and faster than another block. The flying knife is in knife.json of the entities part. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_knife, stone_knife, iron_knife, diamond_knife, golden_knife, knives
Read first: spec Melee: hits, wear and blocking, Melee: mining, Throwing spears, knives and javelins
Files: planning/mods/balkons_weaponmod.contract_b/wooden_knife.json, planning/mods/balkons_weaponmod.contract_b/stone_knife.json, planning/mods/balkons_weaponmod.contract_b/iron_knife.json, planning/mods/balkons_weaponmod.contract_b/diamond_knife.json, planning/mods/balkons_weaponmod.contract_b/golden_knife.json, planning/mods/balkons_weaponmod.contract_b/knives.json

## Comments

### 2026-12-30T03:29:11Z · @test-smith

[test-smith] done: Writer B contracts for the five knives (5 scenarios each) and the knives feature (12): 37 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/wooden_knife.json, planning/mods/balkons_weaponmod.contract_b/stone_knife.json, planning/mods/balkons_weaponmod.contract_b/iron_knife.json, planning/mods/balkons_weaponmod.contract_b/diamond_knife.json, planning/mods/balkons_weaponmod.contract_b/golden_knife.json, planning/mods/balkons_weaponmod.contract_b/knives.json
INDEPENDENCE: writer A's folder, reports, progress and scratch were not opened, listed or searched.
FROM THE JAVA: durability = int(uses x 0.5) = 29/65/125/780/16; damage int(3 + 2 x bonus) = 3/5/7/9/3; push 0.2, gold 0.4, 0.4 up; a hit wears 1, a mined block 2 with no hardness test; speed 1.5 on every block, 15 on cobweb, the only block it is the right tool for; stack 1; sprites 64-68; recipe '#X' (material left, stick right), one knife. Right-click throws at once: random.bow volume 1, pitch 1/(random x 0.4 + 0.8), speed 0.8, spread 3; the entity holds the very stack, so wear, name and enchantments go with it, and the throw itself costs nothing; the hand gets an empty stack; in creative the stack stays and the thrown one cannot be picked up. A thrown hit takes the item's own damage and costs 2 (gone when that passes the maximum). can-throw-knife off: the base weapon's held use of 72000 ticks. knife=false registers neither the items, the recipes nor the bayonet. The iron knife is an ingredient of the bayonet (musket left, knife right), of nothing else. The dispenser code does not name knives.
FROM MEMORY (vanilla 1.2.5, not in the tree): uses 59/131/250/1561/32; bonus 0/1/2/3/0; enchantability 15/5/14/10/22 and that the table offers nothing; that the held use action is the sword's block and halves damage; that the item's own damage leaves out Sharpness; that an unhandled dispenser item is dropped; that planks of any kind match; that a block it cannot harvest ignores a tool's speed; cobweb's hardness 4 and string.
SIDES TAKEN / FLAGS: (1) Sharpness on a thrown knife adds nothing (from memory; only a command can put it on). (2) 'changes neither reach nor swing speed' follows Q-O4. (3) 'none can be enchanted' follows the spec's proposal. (4) the two 'knife off' scenarios follow 'Settings in the port'; the recipe one runs /reload after the switch. (5) stone's mining time is not tested: 1.2.5 and 26.4.1 differ there.
SETTINGS: weaponmod.can-throw-knife, weaponmod.knife.
NOT TESTED: the throw's sound; the sprinting push; whether a worn iron knife makes a bayonet (1.2.5's recipe took only an unworn one, from memory).
CHECK: contract_check.py on a scratch copy: the five items only report 'in the contract, not in the port'; covers and levels compared with the outline by report.py. The brief's cargo and e2e commands were not run (the lead's order).

## Resolution

### 2026-12-30T03:29:11Z · @conductor

Writer B contracts for the five knives (5 scenarios each) and the knives feature (12): 37 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been played.
