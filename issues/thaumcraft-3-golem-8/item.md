---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-placers-a-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem placers: wood, clay, stone: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: wood_golem_worker, clay_golem_worker, advanced_clay_golem_worker, stone_golem_worker, advanced_stone_golem_worker
Read first: spec Golem placers
Java: ItemGolemPlacer:114-207
Files: planning/mods/thaumrust_3.contract_b/wood_golem_worker.json, planning/mods/thaumrust_3.contract_b/clay_golem_worker.json, planning/mods/thaumrust_3.contract_b/advanced_clay_golem_worker.json, planning/mods/thaumrust_3.contract_b/stone_golem_worker.json, planning/mods/thaumrust_3.contract_b/advanced_stone_golem_worker.json

## Comments

### 2026-12-28T00:51:46Z · @test-smith

[test-smith] done: Contract B for the wood, clay, stone, advanced clay and advanced stone golem workers: facts and 49 scenarios from ItemGolemPlacer; every outlined attribute has a scenario at its level. None has been played, as there is no port yet.
Files: planning/mods/thaumrust_3.contract_b/wood_golem_worker.json, planning/mods/thaumrust_3.contract_b/clay_golem_worker.json, planning/mods/thaumrust_3.contract_b/advanced_clay_golem_worker.json, planning/mods/thaumrust_3.contract_b/stone_golem_worker.json, planning/mods/thaumrust_3.contract_b/advanced_stone_golem_worker.json
STATUS: done
TESTS: 49 scenarios added (wood 11, clay 11, stone 9, advanced clay 10, advanced stone 8). cargo test passes (1 existing test, none added). The scenarios have not been played, nor seen to fail: the port does not exist yet.
E2E: dry-run pass; e2e-gen added nothing new.
UNTESTED: facing at random (nextFloat * 360: the golem's AI turns it at once, one reading proves nothing); tooltips (core word, accessory names) and the core overlay sprite (#196 + core), which are in the spec but not outlined attributes; accessories kept on the item ('deco'), not outlined for these items; the half block on fences, which these kinds can never reach because a fence has no inventory.
CONVENTIONS: the core is written custom_data={core:N}, as in the other contract_b golem files; the outline does not fix that name. The core scenario reads the core back through the casting wand (ItemWandCasting:101-126), so it needs wand_of_the_apprentice; the owner scenario needs sword_of_the_zephyr (ItemElementalSword:87). The refusals on a furnace side and on the arcane worktable close the block's own screen with escape: onItemUseFirst returns false there, so the block is still activated.
COMMAND NEEDED: none.
The files were written by a throwaway script, target/fleet/gen_golem8.py. I did not open the other contract folder; contract-compare only showed that writer A has no file yet for these five.

## Resolution

### 2026-12-28T00:51:46Z · @conductor

Contract B for the wood, clay, stone, advanced clay and advanced stone golem workers: facts and 49 scenarios from ItemGolemPlacer; every outlined attribute has a scenario at its level. None has been p
