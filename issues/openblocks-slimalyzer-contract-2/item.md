---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-slimalyzer-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: slimalyzer: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section slimalyzer. Done: the file exists and make contract-check passes for slimalyzer.

Size: ~40k tokens.
Covers: slimalyzer
Read first: spec slimalyzer
Files: planning/mods/openblocks.contract_b/slimalyzer.json

## Comments

### 2026-12-30T00:38:45Z · @test-smith

[test-smith] partial: slimalyzer contract written (item facts, recipe, 60-chunk sampling and same-chunk scenarios); two attributes untested because the harness has no sound-check step and the null-holder branch is unreachable.
Files: planning/mods/openblocks.contract_b/slimalyzer.json
TESTS: 4 scenarios added; E2E: not run (no code yet, contract-check passes). UNTESTED: 'L3: damage goes 0 to 1 plays openblocks:slimalyzer.signal at the holder, not on the way back' (no sound step); 'L3: no holder sets damage 0' (null-holder branch not reachable by a player-held stack). Sprites given as registered names openblocks:slimeoff / openblocks:slimeon (archive path not confirmed). Recipe ingredients use vanilla ids for c: tags. Chunk-one-in-ten scenario samples 60 chunks and expects a sum of damage in 1..20 (about 0.2 percent false-fail chance). Did not see or open the other contract folder.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
