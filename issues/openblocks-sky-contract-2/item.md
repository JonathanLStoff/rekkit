---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:decor-sky-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sky: contract (writer B)

Write the contract for sky from the Java: shape, face sprites (sky_inactive), sprite, stack size, hardness, and a scenario per attribute of planning/mods/openblocks.parts/decor.features.json for sky. Done: the file exists and make contract-check passes for sky.

Size: ~40k tokens.
Covers: sky
Read first: spec sky
Java: BlockSky, TileEntitySky
Files: planning/mods/openblocks.contract_b/sky.json

## Comments

### 2026-12-30T01:03:10Z · @test-smith

[test-smith] done: Writer B contract for sky (BlockSky): full cube shape, facing none, sky_inactive face, 8 scenarios over the attributes; check_b reports only the see-through attribute, which no step can measure.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/sky.json
TESTS: 8 scenarios written (levels 1, 3, 4). E2E: not run (no code, per brief). UNTESTED: (1) 'the active sky shows the world's sky through it' (depth write at AfterSky, alpha 0): a client render pipeline, no step can read it; left out, the check still names it as missing. (2) 'an active block has an empty selection box and no model' and 'inactive is a cube with texture sky_inactive': the selection box and model are not readable by a step; the cube and texture are checked by contract-check pixel compare and placement. (3) 'registered, creative tab': the tab is not readable by a step; the scenario proves the normal and inverted items place to metadata 0 and 1 only. (4) 'material iron': map colour is not checked in the engine (spec open question); the tooltip part is covered by the Inverted tooltip scenario. (5) the one-tick delay of the redstone flip: the steps wait in whole ticks only, so the scenario proves the state after 3 ticks, not the exact tick. Assumptions for the builder: the state names are inverted and powered (metadata bits 1 and 2), the derived active flag is readable as 'active' in the block reply, the inverted item is written openblocks:sky[custom_data={inverted:1}], expect_block takes [x,y,z,regex], and the inventory reply shows tooltip text (Java: openblocks.misc.inverted = Inverted). Hardness: none set in the Java (BlockSky only calls super(Material.iron), OpenBlock adds the creative tab), so no hardness field. Name taken from en_US.lang: 'Sky Block'.

## Resolution

### 2026-12-30T01:03:11Z · @conductor

Writer B contract for sky (BlockSky): full cube shape, facing none, sky_inactive face, 8 scenarios over the attributes; check_b reports only the see-through attribute, which no step can measure.
