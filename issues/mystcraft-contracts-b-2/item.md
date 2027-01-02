---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-b-g1
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: writing desk, book binder, link modifier, lectern, book stand (independent check)

Write one contract file per block for these five blocks, independently from the Java and the spec's Machines section, in the same fields as the other contract ticket. GUI: 8 tile slots, 4 notebook tabs and 4 page slots at the same positions, plus the ink tank gauge (16 x 70 px, filled to ink/1000). Do not read the other contract. Done: make contract-check is clean for these four blocks.

Size: ~60k tokens.
Covers: bookbinder, linkmodder, lectern, bookstand
Read first: spec Machines / devices, Complete registry, Hazards
Java: BlockBookBinder#a, BlockLinkModifier#a, BlockLectern#a, BlockBookstand#a
Files: planning/mods/mystcraft.contract_b/bookbinder.json, planning/mods/mystcraft.contract_b/linkmodder.json, planning/mods/mystcraft.contract_b/lectern.json, planning/mods/mystcraft.contract_b/bookstand.json

## Comments

### 2026-12-31T10:46:40Z · @test-smith

[test-smith] partial: Wrote B contracts for bookbinder, bookstand, lectern, linkmodder. Not run through make contract-check.
Files: planning/mods/mystcraft.contract_b/bookbinder.json, planning/mods/mystcraft.contract_b/bookstand.json, planning/mods/mystcraft.contract_b/lectern.json, planning/mods/mystcraft.contract_b/linkmodder.json
Outline vs Java: lectern box is 0..7/16 tall (outline full); bookstand box [2,0,2,14,12,14] with 3 sub-boxes (outline multibox); linkmodder Java gives 254 to north and west, 253 to south and east (outline and asset-map say back=254). Lectern and bookstand have no asset-map slice; faces use terrain index 4 inherited from the base class (sheet unverified). Step argument forms for expect_block, expect_data, expect_container, expect_entity, reload_chunk and key were assumed from the step names, not read from harness.md. Stored-item data paths (Book.id, Rotation) are assumed. Linkmodder drop scenario is weak.

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
