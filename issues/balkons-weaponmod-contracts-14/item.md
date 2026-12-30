---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-warhammers-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): warhammers

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Smash with a mob 2 blocks away and glass around: the mob hurt, the player and glass whole, durability +4. A second smash straight after does nothing. A new smash 600 ticks later works. Let go at 20 ticks: nothing. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~110k tokens.
Covers: wooden_warhammer, stone_warhammer, iron_warhammer, diamond_warhammer, golden_warhammer, warhammers
Read first: spec Warhammer smash, Melee: mining
Files: planning/mods/balkons_weaponmod.contract_b/wooden_warhammer.json, planning/mods/balkons_weaponmod.contract_b/stone_warhammer.json, planning/mods/balkons_weaponmod.contract_b/iron_warhammer.json, planning/mods/balkons_weaponmod.contract_b/diamond_warhammer.json, planning/mods/balkons_weaponmod.contract_b/golden_warhammer.json, planning/mods/balkons_weaponmod.contract_b/warhammers.json

## Comments

### 2026-12-30T03:25:31Z · @test-smith

[test-smith] done: Writer B contracts for the five warhammers (5 scenarios each) and the warhammers feature (15): 40 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/wooden_warhammer.json, planning/mods/balkons_weaponmod.contract_b/stone_warhammer.json, planning/mods/balkons_weaponmod.contract_b/iron_warhammer.json, planning/mods/balkons_weaponmod.contract_b/diamond_warhammer.json, planning/mods/balkons_weaponmod.contract_b/golden_warhammer.json, planning/mods/balkons_weaponmod.contract_b/warhammers.json
INDEPENDENCE: writer A's folder, reports, progress and scratch were not opened, listed or searched.
FROM THE JAVA: durability = material uses x 1; damage = int(4 + 2 x bonus); push 0.8, gold 1.0, 0.4 up; a hit wears 1, a mined block 2 with no hardness test; mining speed 2/3/4/5/2 on every block, never the right tool; sprites 48-52; recipe #X# / #X# / ' X '. Right-click raises it only when rested, a held use of up to 72000 ticks, drawn as a bow. Let go: (t*t + 2t)/4 above 1, t = ticks/20, so 25 ticks; longer adds nothing. In water: no swing, blast, wear or rest. Smash: swing, blast of power damage/2 (whole-number damage, so 2/3/4/5/2) with the player as its source, no fire, no broken blocks, small particles only, random.explode volume 4, then the rest of 30000 ms real time, then 4 wear. The client keeps the rest in one static for all hammers and players of that game; it is read only when the hold starts, and leaving a world does not clear it. The server class keeps one entry per player but its reset sets the last attack to 0, so the server never holds anyone back. Setting warhammer=false registers neither items nor recipes. The dispenser code names only ammunition and gunpowder and leaves everything else to vanilla.
FROM MEMORY (vanilla 1.2.5, not in the tree): uses 59/131/250/1561/32; bonus 0/1/2/3/0; the blast's reach of twice its power and its hurt formula (factor 8 then, 7 in 26.4.1, both accepted); the client's eye offset, which puts the centre 1.5 above the feet; that the water test is 'touches water'; that a block it cannot harvest ignores a tool's speed; that the enchanting table offers nothing; an unhandled dispenser item is dropped; that only the sword's action blocks damage.
SIDES TAKEN / FLAGS: (1) The rest is counted in ticks, as the spec says: before each smash the scenarios wait 620 ticks at 100 ticks a second, so a port that counts real time fails them. (2) 'the rest goes on after leaving and coming back' follows the original's static, which outlives a world; a port that forgets it at logout fails. (3) 'changes neither reach nor swing speed' follows Q-O4. (4) 'none can be enchanted' follows the spec's proposal. (5) the two 'warhammer off' scenarios follow 'Settings in the port'; the recipe one runs /reload after the switch. (6) stone's mining time is not tested: 1.2.5 and 26.4.1 differ there. (7) Holds run at 10 ticks a second, 20 and 27 ticks long, so the command's own delay should stay within the 25 tick limit; not played.
SETTINGS: weaponmod.warhammer.
NOT TESTED: another player's hammer during the rest (needs a second player), so that half of the REST attribute is marked covered but is not proven; sound, particles, the arm's swing and the bow pose (a person looks); the sprinting push; the 24/25 tick boundary itself.
CHECK: contract_check.py on a scratch copy: the five items only report 'in the contract, not in the port'; covers and levels compared with the outline by report.py.

## Resolution

### 2026-12-30T03:25:31Z · @conductor

Writer B contracts for the five warhammers (5 scenarios each) and the warhammers feature (15): 40 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been play
