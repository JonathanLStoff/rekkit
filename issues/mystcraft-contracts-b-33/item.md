---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:umbrella-gaps-contracts-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
- needs-split
---

# mystcraft: Contracts B: creative_tabs, crafting_recipes, network_packets, treasure_loot

Write the second, independent contract of each pair for these features from the part spec. One level 3 or 4 scenario per attribute. Spec: the part spec for these features. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: creative_tabs, crafting_recipes, network_packets, treasure_loot
Read first: spec Items and blocks
Files: planning/mods/mystcraft.contract_b/creative_tabs.json, planning/mods/mystcraft.contract_b/crafting_recipes.json, planning/mods/mystcraft.contract_b/network_packets.json, planning/mods/mystcraft.contract_b/treasure_loot.json

## Comments

### 2026-12-31T20:41:20Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:41:20Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
