---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:umbrella-gaps-contracts-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: creative_tabs, crafting_recipes, network_packets, treasure_loot

Write the first contract of each pair for these features from the part spec. One level 3 or 4 scenario per attribute. Spec: the part spec for these features. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: creative_tabs, crafting_recipes, network_packets, treasure_loot
Read first: spec Items and blocks
Files: planning/mods/mystcraft.contract/creative_tabs.json, planning/mods/mystcraft.contract/crafting_recipes.json, planning/mods/mystcraft.contract/network_packets.json, planning/mods/mystcraft.contract/treasure_loot.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
