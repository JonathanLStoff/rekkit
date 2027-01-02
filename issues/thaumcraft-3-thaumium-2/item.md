---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-thaumium-tools-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Thaumium tools: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~170k tokens.
Covers: thaumium_shovel, thaumium_pickaxe, thaumium_axe, thaumium_sword, thaumium_hoe
Read first: spec Thaumium tools and armour, Repair by vis
Java: ItemThaumiumPickaxe:18-31
Files: planning/mods/thaumrust_3.contract_b/thaumium_shovel.json, planning/mods/thaumrust_3.contract_b/thaumium_pickaxe.json, planning/mods/thaumrust_3.contract_b/thaumium_axe.json, planning/mods/thaumrust_3.contract_b/thaumium_sword.json, planning/mods/thaumrust_3.contract_b/thaumium_hoe.json

## Comments

### 2026-12-28T02:36:11Z · @test-smith

[test-smith] done: Contract B for the five thaumium tools: 30 scenarios, every outlined attribute covered. None has been played yet, and the brief had shown me contract A's entries.
Files: planning/mods/thaumrust_3.contract_b/thaumium_shovel.json, planning/mods/thaumrust_3.contract_b/thaumium_pickaxe.json, planning/mods/thaumrust_3.contract_b/thaumium_axe.json, planning/mods/thaumrust_3.contract_b/thaumium_sword.json, planning/mods/thaumrust_3.contract_b/thaumium_hoe.json
STATUS: done
TESTS: 30 scenarios added (6 a tool), not played: the items do not exist yet, so none has been seen to pass or fail. cargo test passes (1 test, already there; none added). e2e-gen: nothing new.
E2E: dry-run pass, but it does not read contract_b (none of these scenarios is in its report), so it says nothing about these files. What was checked: they are valid JSON and every outlined attribute is named in a covers.
INDEPENDENCE: I did not open the other contract folder, but the brief printed contract A's full entries (sprite, durability, held, use, notes) and its 20 scenario titles for these items before I wrote. Agreement between A and B on these five is therefore weaker evidence than usual, above all: attack damage, the sword equal to iron, the diamond-tool comparison, wear per block and hit, the hoe taking no wear from hits. Sprites, material numbers, anvil item, hoe enchantability and Repair were read from the Java (Config:577-583, ThaumcraftApi:22, ItemThaumium*, EventHandler#doRepair and #livingTick, AuraManager#decreaseClosestAura).
FROM KNOWLEDGE OF 1.4.7, NOT READ: the base classes (vj, uy, un, vu, uo) are vanilla and not in the decompiled mod. Base attack 1/2/3/4, wear 1 a block and 2 a hit (sword the reverse), a hoe wearing only by tilling, and a quarter of the uses an ingot on the anvil come from there.
TO WATCH ON THE FIRST RUN: mining time is the 'ticks' of horizon-ctl break, with block_break_speed lowered so tools differ clearly; the windows allow 4 to 6 ticks over the computed time. The Repair scenarios assume 'node level' replies with the level as its first number.
UNTESTED: uncommon rarity, enchantability (22, hoe 5) and recipes: unit tests. Sword blocking: not outlined, see follow_ups. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:36:11Z · @conductor

Contract B for the five thaumium tools: 30 scenarios, every outlined attribute covered. None has been played yet, and the brief had shown me contract A's entries.
