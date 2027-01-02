---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-clusters-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Native clusters: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~192k tokens.
Covers: native_iron_cluster, native_gold_cluster, native_copper_cluster, native_tin_cluster, native_silver_cluster, native_lead_cluster
Read first: spec Nuggets, clusters and food
Java: Utils#findSpecialMiningResult
Files: planning/mods/thaumrust_3.contract_b/native_iron_cluster.json, planning/mods/thaumrust_3.contract_b/native_gold_cluster.json, planning/mods/thaumrust_3.contract_b/native_copper_cluster.json, planning/mods/thaumrust_3.contract_b/native_tin_cluster.json, planning/mods/thaumrust_3.contract_b/native_silver_cluster.json, planning/mods/thaumrust_3.contract_b/native_lead_cluster.json

## Comments

### 2026-12-28T01:46:13Z · @test-smith

[test-smith] done: Contract B for the six native clusters: sprite, stack size and two level 2 scenarios each (two ingots per cluster, 1 experience on taking them). Not yet played live.
Files: planning/mods/thaumrust_3.contract_b/native_iron_cluster.json, planning/mods/thaumrust_3.contract_b/native_gold_cluster.json, planning/mods/thaumrust_3.contract_b/native_copper_cluster.json, planning/mods/thaumrust_3.contract_b/native_tin_cluster.json, planning/mods/thaumrust_3.contract_b/native_silver_cluster.json, planning/mods/thaumrust_3.contract_b/native_lead_cluster.json
STATUS: done. TESTS: 12 contract scenarios added, none played live; cargo test passes (no Rust tests added). E2E: dry-run pass, but its output does not show whether it reads contract_b, so it is no evidence for these files; e2e-gen added nothing new. The files parse as JSON, and the count regex matches 2 ingots and rejects 1 and 20. INDEPENDENCE: I did not open the other contract folder, but the brief itself printed merged contract data (sprites and max_stack for all but lead) and the names of 10 existing scenarios (all but lead), including 'gives 1 experience'. I then checked sprites, stack size, ingot counts and experience value against ItemNugget and Config, but the choice of scenarios is not independent of contract A. ASSUMPTIONS: tin and silver scenarios need rustpower_2 and lead needs thermal_expansion ('with'), so they are skipped in a session without them; a furnace's output slot is taken as menu slot 302 (own slots start at 300); '~2 ~ ~' in /data is relative to the player, as in rustpower_2's ore_tin. UNTESTED: no recipe when no mod has the metal (a scenario cannot require a mod to be absent); clusters of a missing metal hidden from the creative tab (ItemNugget:20-44), not an outlined attribute; ore mining giving clusters (Utils#findSpecialMiningResult) belongs to the tool that calls it.

## Resolution

### 2026-12-28T01:46:13Z · @conductor

Contract B for the six native clusters: sprite, stack size and two level 2 scenarios each (two ingots per cluster, 1 experience on taking them). Not yet played live.
