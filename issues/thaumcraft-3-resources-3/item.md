---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-resources-b-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Resources 2 of 2: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: enchanted_fabric, flux_filter, knowledge_fragment, mirrored_glass
Read first: spec Resources and shards
Files: planning/mods/thaumrust_3.contract/enchanted_fabric.json, planning/mods/thaumrust_3.contract/flux_filter.json, planning/mods/thaumrust_3.contract/knowledge_fragment.json, planning/mods/thaumrust_3.contract/mirrored_glass.json

## Comments

### 2026-12-28T02:18:19Z · @test-smith

[test-smith] done: Contract A written for enchanted_fabric, flux_filter, knowledge_fragment and mirrored_glass: 8 scenarios, every outlined attribute covered. Dry run only: the items are not in the port yet, so no scenario has been played.
Files: planning/mods/thaumrust_3.contract/enchanted_fabric.json, planning/mods/thaumrust_3.contract/flux_filter.json, planning/mods/thaumrust_3.contract/knowledge_fragment.json, planning/mods/thaumrust_3.contract/mirrored_glass.json
STATUS: done
TESTS: 8 scenarios added (enchanted_fabric 4, flux_filter 1, knowledge_fragment 2, mirrored_glass 1); no Rust tests added; cargo test passes.
E2E: dry-run pass; e2e-gen added nothing new. contract-check reports the four items only as 'missing -> content-author' (in the contract, not in the port). No scenario has run live or been seen to fail.
UNTESTED: no outlined attribute is without a scenario. What a blank research note becomes at the research table is left to research_progress.
SOURCES: sprites and stack from ItemResource:10-29 (208 + meta, stack 64). Robe repair: ItemRobeArmor:32-34, a quarter of the uses a fabric (100, 93, 81), the quarter being the vanilla anvil's rule and the uses the spec's. Flux filter: Config:1252-1263. Mirrored glass: Config:1036-1044. Research notes: Config:824. Enchanted fabric's own recipe (Config:962-964) has no attribute in the outline and is tested with empty covers.
READ FROM OBFUSCATED NAMES, by the field order (up.p = item 266, amq.bt = block 102): the flux filter takes gold ingots, not iron, and mirrored glass takes a glass pane, not a glass block. If contract B differs, settle these two first.
LIVE-RUN RISKS: the scenarios read the wand's vis from the inventory reply, as wands.json does, and rely on the altar re-reading its aspect sources within 25 ticks (the original looks every 20).
The other contract folder was not opened. No COMMAND NEEDED. The generator script is target/fleet/gen_res3.py (scratch).

## Resolution

### 2026-12-28T02:18:19Z · @conductor

Contract A written for enchanted_fabric, flux_filter, knowledge_fragment and mirrored_glass: 8 scenarios, every outlined attribute covered. Dry run only: the items are not in the port yet, so no scena
