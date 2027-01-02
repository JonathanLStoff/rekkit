---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-clusters-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Native clusters: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~192k tokens.
Covers: native_iron_cluster, native_gold_cluster, native_copper_cluster, native_tin_cluster, native_silver_cluster, native_lead_cluster
Read first: spec Nuggets, clusters and food
Java: Utils#findSpecialMiningResult
Files: planning/mods/thaumrust_3.contract/native_iron_cluster.json, planning/mods/thaumrust_3.contract/native_gold_cluster.json, planning/mods/thaumrust_3.contract/native_copper_cluster.json, planning/mods/thaumrust_3.contract/native_tin_cluster.json, planning/mods/thaumrust_3.contract/native_silver_cluster.json, planning/mods/thaumrust_3.contract/native_lead_cluster.json

## Comments

### 2026-12-28T01:44:11Z · @test-smith

[test-smith] done: Contract A for the six native clusters: sprite, stack size and two level 2 smelting scenarios each; every outlined attribute is covered. Not played live: the items are not in the port yet.
Files: planning/mods/thaumrust_3.contract/native_iron_cluster.json, planning/mods/thaumrust_3.contract/native_gold_cluster.json, planning/mods/thaumrust_3.contract/native_copper_cluster.json, planning/mods/thaumrust_3.contract/native_tin_cluster.json, planning/mods/thaumrust_3.contract/native_silver_cluster.json, planning/mods/thaumrust_3.contract/native_lead_cluster.json
STATUS: done
TESTS: 12 scenarios added (2 per cluster), none played live. cargo test passes (1 existing test; no Rust tests added).
E2E: dry-run pass; e2e-gen added nothing new.
CONTRACT-CHECK: still exits 1. For the clusters the only lines left are 'in the contract, not in the port' (content-author); no attribute is reported untested. Only cluster lines were looked at.
SOURCES: ItemNugget constructor (stack 64, ss_world.png) and b(int) (icon 144 + meta); smelting to 2 ingots at 1.0 xp: Config 612 iron, 613 gold, 2880 copper, 2908 tin, 2936 silver, 3049 lead.
CHOICES: copper has no 'with', since copper is vanilla now. Tin, silver and lead run 'with' thermal_expansion, the one mod whose c:ingots tags have all three, so a thaumcraft_3-only session skips them. They accept any mod's <metal>_ingot, because the original uses the first ingot registered.
TO WATCH on the first live run: click_slot 302 is taken to be the vanilla furnace's output (container slots start at 300), and the xp regex expects 'has N experience points'.
UNTESTED: (1) without the metal, tin, silver and lead clusters do not smelt and are not in the creative tab (ItemNugget#a, Config.found*): a scenario can require another mod but not its absence. (2) How clusters are obtained (Utils#findSpecialMiningResult, infusion): not an attribute of these items.
The other contract folder was not opened or seen.
LEFTOVER: target/fleet/gen_clusters.py, an unused scratch script (running it needed an approval); safe to delete.

## Resolution

### 2026-12-28T01:44:11Z · @conductor

Contract A for the six native clusters: sprite, stack size and two level 2 smelting scenarios each; every outlined attribute is covered. Not played live: the items are not in the port yet.
