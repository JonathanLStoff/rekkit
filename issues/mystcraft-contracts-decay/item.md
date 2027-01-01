---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-a-g3
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: decay block, flowing and still myst lava, volcano controller

Write contract files for the decay block, both lava blocks and the volcano controller from the Java: light, tick behaviour, basalt conversion, decay handler per metadata. Scenarios with the original's numbers. Do not read the port. Done: make contract-check is clean for these four blocks.

Size: ~60k tokens.
Covers: unstable, lavaflow, lavastill, volcanocontroller
Read first: spec Machines / devices, Hazards
Java: BlockDecay#b, BlockMystLavaMoving#b, BlockVolcanoController#b
Files: planning/mods/mystcraft.contract/unstable.json, planning/mods/mystcraft.contract/lavaflow.json, planning/mods/mystcraft.contract/lavastill.json, planning/mods/mystcraft.contract/volcanocontroller.json

## Comments

### 2026-12-31T10:44:38Z · @test-smith

[test-smith] partial: Decay and lava A contracts written; volcano controller written.
Files: planning/mods/mystcraft.contract/unstable.json, planning/mods/mystcraft.contract/lavaflow.json, planning/mods/mystcraft.contract/lavastill.json, planning/mods/mystcraft.contract/volcanocontroller.json
faces left as UNRESOLVED placeholders: the terrain sheet path for decay handler indices 32-38 and the lava/volcano texture sheets are not found in the outline or asset-map, so contract-check will fail until resolved. Lava face texture assumed vanilla lava. Scenario names for the decay per-handler hardness are not in the outline.

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
