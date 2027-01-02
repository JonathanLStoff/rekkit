---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-chips-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (B): chips

Write the 6 files in planning/mods/ccsensors.contract_b/ from the spec and the Java, every outlined attribute with a scenario at its level. Craft in a crafting table through its slots. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~100k tokens.
Covers: redstone_chip, iron_chip, gold_chip, diamond_chip, glass_chip, stone_chip
Read first: spec 4.1 Redstone chips, 7. Recipes
Java: mod_ccSensors#addComputerChipRecipe, ItemChip#b
Files: planning/mods/ccsensors.contract_b/redstone_chip.json, planning/mods/ccsensors.contract_b/iron_chip.json, planning/mods/ccsensors.contract_b/gold_chip.json, planning/mods/ccsensors.contract_b/diamond_chip.json, planning/mods/ccsensors.contract_b/glass_chip.json, planning/mods/ccsensors.contract_b/stone_chip.json

## Comments

### 2026-12-29T23:32:36Z · @test-smith

[test-smith] done: Six chip B contracts written from the Java (ItemChip constructor, b, getTextureFile; addComputerChipRecipe; load): 17 scenarios. Files parse and every outlined attribute is covered. No scenario has been played.
Files: planning/mods/ccsensors.contract_b/redstone_chip.json, planning/mods/ccsensors.contract_b/iron_chip.json, planning/mods/ccsensors.contract_b/gold_chip.json, planning/mods/ccsensors.contract_b/diamond_chip.json, planning/mods/ccsensors.contract_b/glass_chip.json, planning/mods/ccsensors.contract_b/stone_chip.json
Skipped by the lead's order: cargo test, e2e-gen, e2e-mod DRY_RUN. obsidian_chip (ItemChip meta 6, sprite items.png#70, crafted from obsidian between two iron chips) is not in the brief, so it has no B contract from this ticket. The 64-stack scenarios cover no outlined attribute (covers is empty). Crafting-table slot ids (grid 100-108, result 200) follow other mods' contracts; harness.md says only that a container's own slots start at 300.

## Resolution

### 2026-12-29T23:32:36Z · @conductor

Six chip B contracts written from the Java (ItemChip constructor, b, getTextureFile; addComputerChipRecipe; load): 17 scenarios. Files parse and every outlined attribute is covered. No scenario has be
