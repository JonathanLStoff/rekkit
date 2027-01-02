---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:redstone-village_highlighter-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Village highlighter: second contract from the Java

Write the second contract for village_highlighter, from the same Java and spec section, independently: the client draw while powered (thin boxes on the outer edges of each marked section, one colour), the model parts, the render box. One scenario per attribute. Do not read the other contract. Done: the file exists and make contract-check is clean for village_highlighter.

Size: ~40k tokens.
Covers: village_highlighter
Read first: spec village_highlighter
Java: TileEntityVillageHighlighterRenderer#func_147500_a, TileEntityVillageHighlighterRenderer#drawBox, ModelVillage#render
Files: planning/mods/openblocks.contract_b/village_highlighter.json

## Comments

### 2026-12-30T00:45:07Z · @test-smith

[test-smith] done: Second village_highlighter contract written from the Java (planning/mods/openblocks.contract_b/village_highlighter.json): 6 attributes, 4 scenarios (levels 1 and 3). The file parses as JSON; make contract-check reads planning/mods/openblocks.contract/ only, so it did not check my file. The client draw, the marking and the sync are not testable by any step (listed in notes).
Files: planning/mods/openblocks.contract_b/village_highlighter.json
TESTS: 4 scenarios added (level 1 placement and draw by its block entity; level 3 redstone 0 with no village; level 3 a village placed with the 'place structure' command lights a wire beside the block to 15, covering the redstone attribute and the L4 wire attribute). E2E: not run (no code of the mod exists yet). CHECK: make contract-check MOD=openblocks reads planning/mods/openblocks.contract/ only, not contract_b; its output for village_highlighter lines is the other folder's file, which I ignored. UNTESTED: (1) 'the client draws the outer edges of each marked section as thin boxes while powered, one colour': client-only render; no step reads a client draw. (2) 'every 10 server ticks marks the chunk sections ... synced to clients': the marked list is not readable by any step (no NBT name in the spec, and the sync is to clients only); the timing shows only through the 10-tick neighbour update, which the 40-tick wait does not isolate. (3) 'the marked sections sync to clients every 10 ticks; the view distance is 256 blocks': client sync and render distance are not reachable by a step. (4) 'powers a comparator or door': only the wire is tested; a door and a comparator are the same rule and are not scenarios. RISKS for the port's run: the village is placed at [-12,0,-12] with 'place structure minecraft:village_plains', and the highlighter and wire are set after the first 20-tick check: the village's own blocks could overwrite them, and the village may not reach the plot's cells, so the 15 scenario may need a bigger 'area' or another placement; the 15 expectation also assumes the Java's canVillagersBreed holds for that village (see follow_up). The block's default outline is a full cube (no setBlockBounds in BlockVillageHighlighter), so shape is 'full'.

## Resolution

### 2026-12-30T00:45:07Z · @conductor

Second village_highlighter contract written from the Java (planning/mods/openblocks.contract_b/village_highlighter.json): 6 attributes, 4 scenarios (levels 1 and 3). The file parses as JSON; make cont
