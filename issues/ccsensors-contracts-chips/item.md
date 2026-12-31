---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-chips-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (A): chips

The 6 files in planning/mods/ccsensors.contract/ are already written from the Java by the spec pass. Check each against the spec and the Java named here, scenario by scenario, and correct what is wrong; add nothing for show. Craft in a crafting table through its slots. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~50k tokens.
Covers: redstone_chip, iron_chip, gold_chip, diamond_chip, glass_chip, stone_chip
Read first: spec 4.1 Redstone chips, 7. Recipes
Java: mod_ccSensors#addComputerChipRecipe, ItemChip#b
Files: planning/mods/ccsensors.contract/redstone_chip.json, planning/mods/ccsensors.contract/iron_chip.json, planning/mods/ccsensors.contract/gold_chip.json, planning/mods/ccsensors.contract/diamond_chip.json, planning/mods/ccsensors.contract/glass_chip.json, planning/mods/ccsensors.contract/stone_chip.json

## Comments

### 2026-12-29T23:28:26Z · @test-smith

[test-smith] done: Audited the 6 chip contracts (6 scenarios) against spec 4.1 and 7 and the Java (mod_ccSensors#load, addComputerChipRecipe, ItemChip): all fields, recipes and slot steps match; no file changed. contract-check OWNER=test-smith: clean.
Files: planning/mods/ccsensors.contract/redstone_chip.json, planning/mods/ccsensors.contract/iron_chip.json, planning/mods/ccsensors.contract/gold_chip.json, planning/mods/ccsensors.contract/diamond_chip.json, planning/mods/ccsensors.contract/glass_chip.json, planning/mods/ccsensors.contract/stone_chip.json
Files listed were audited, not edited. Skipped on the lead's order: cargo test, make e2e-gen, make e2e-mod DRY_RUN. The scenarios have not been played in the game. Slot ids 100-108 and 200 confirmed in horizon-client inventory_slots.rs. obsidian_chip (ItemChip meta 6) is not in this ticket and was not audited.

## Resolution

### 2026-12-29T23:28:26Z · @conductor

Audited the 6 chip contracts (6 scenarios) against spec 4.1 and 7 and the Java (mod_ccSensors#load, addComputerChipRecipe, ItemChip): all fields, recipes and slot steps match; no file changed. contrac
