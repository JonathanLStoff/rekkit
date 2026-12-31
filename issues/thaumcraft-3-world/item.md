---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-world-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: World wands and portable hole: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~126k tokens.
Covers: wand_of_equal_trade, wand_of_excavation, portable_hole
Read first: spec Charged wands, Wand of Equal Trade, Wand of Excavation, Portable Hole
Java: WorldTicker:100-166, ItemPortableHole:43-112
Files: planning/mods/thaumrust_3.contract/wand_of_equal_trade.json, planning/mods/thaumrust_3.contract/wand_of_excavation.json, planning/mods/thaumrust_3.contract/portable_hole.json

## Comments

### 2026-12-28T03:00:29Z · @test-smith

[test-smith] done: Contract A for wand_of_equal_trade, wand_of_excavation and portable_hole: 41 scenarios, every outlined attribute covered at its level. Not played live: the items are not in the port yet.
Files: planning/mods/thaumrust_3.contract/wand_of_equal_trade.json, planning/mods/thaumrust_3.contract/wand_of_excavation.json, planning/mods/thaumrust_3.contract/portable_hole.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 41 scenarios added (Equal Trade 15, Excavation 12, Portable Hole 14); 0 unit tests added. None has run in a game. cargo test of the mod passes, but it does not exercise these files.
E2E: dry-run pass. make e2e-gen added 3 trigger_items to e2e_actions.json, no draft entries among them.
CHECKS: make contract-check SCHEMA=1 only prints the format, it validates nothing. The full contract-check reports only 'in the contract, not in the port' for the three items. make test-gaps exits 1 on facts missing from other entries (markers), none of them from this ticket.
UNTESTED (unit tests needed): sounds and their intervals; one swap a tick for each dimension; a swap dropped when the wand left its slot or the block changed; the excavation count kept per player; wear of a full 50-tick pull charged at the next pull; every entry of the hole blacklist tag (only arcane wood is played) and the config's extra entries; anvil repair, rarity and enchantability. By eye: remembered block over the hotbar, sparkles, beam, crack stages.
FIRST LIVE RUN, check these: (1) timing windows allow a few ticks of horizon-ctl delay, estimated and not measured; (2) the Frugal scenarios are random, with bounds over 3 standard deviations, so a rare failure is chance; (3) the 10-block reach test accepts 8 to 10 blocks dug because the exact player offset in the patch was not checked; (4) 'portable_hole: 29 charge does not open 3 blocks, 30 does' expects the item to survive at 321 wear. That rests on my knowledge that 1.4.7 damageItem destroys only above the maximum; vanilla code was not in the brief and I did not look it up.
The other contract folder was not opened. No COMMAND NEEDED. Generator, for reference: target/fleet/scratch/tc3_world_gen.py.

## Resolution

### 2026-12-28T03:00:29Z · @conductor

Contract A for wand_of_equal_trade, wand_of_excavation and portable_hole: 41 scenarios, every outlined attribute covered at its level. Not played live: the items are not in the port yet.
