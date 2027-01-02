---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-angle-phase-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: north, south, west, noon, rising and setting modifiers (second)

Write the second, independent contract of each pair for the same six modifiers, from the part spec alone and without copying other_b2-contracts-angle-phase-a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: mod_north, mod_south, mod_west, mod_noon, mod_rising, mod_setting
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/mod_north.json, planning/mods/mystcraft.contract_b/mod_south.json, planning/mods/mystcraft.contract_b/mod_west.json, planning/mods/mystcraft.contract_b/mod_noon.json, planning/mods/mystcraft.contract_b/mod_rising.json, planning/mods/mystcraft.contract_b/mod_setting.json

## Comments

### 2026-12-31T20:42:34Z · @test-smith

[test-smith] done: Wrote six independent second contracts (mod_north, mod_south, mod_west, mod_noon, mod_rising, mod_setting) in planning/mods/mystcraft.contract_b/. Each has one L4 photo-diff scenario per the feature's L4 attribute and a not_observable entry for the L3 age-symbol registration. make contract-check MOD=mystcraft reports 0 problems.
Files: planning/mods/mystcraft.contract_b/mod_north.json, planning/mods/mystcraft.contract_b/mod_south.json, planning/mods/mystcraft.contract_b/mod_west.json, planning/mods/mystcraft.contract_b/mod_noon.json, planning/mods/mystcraft.contract_b/mod_rising.json, planning/mods/mystcraft.contract_b/mod_setting.json
Scenario count: 1 each. Not checkable by scenario: L3 rarity and poem registration (book round trip stores any page string). Scenarios check sun bearing/height only, not the angle or phase value. Not run in game. Spec's L4 averaged-value wording is only partly testable.

## Resolution

### 2026-12-31T20:42:34Z · @conductor

Wrote six independent second contracts (mod_north, mod_south, mod_west, mod_noon, mod_rising, mod_setting) in planning/mods/mystcraft.contract_b/. Each has one L4 photo-diff scenario per the feature's
