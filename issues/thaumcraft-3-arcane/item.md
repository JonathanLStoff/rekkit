---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-bore-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane bore and base: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for arcane_bore, arcane_bore_base from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy.

Size: ~150k tokens.
Covers: arcane_bore, arcane_bore_base
Read first: spec Arcane Bore block entity, Arcane Bore Base block entity
Java: TileArcaneBore#findNextBlockToDig, TileArcaneBore:193-290, BlockWoodenDevice:47-93, BlockWoodenDevice:153-183, ContainerArcaneBore:9-26
Files: planning/mods/thaumrust_3.contract/arcane_bore.json, planning/mods/thaumrust_3.contract/arcane_bore_base.json

## Comments

### 2026-12-27T23:20:46Z · @test-smith

[test-smith] done: Contract A written for arcane_bore and arcane_bore_base: every field, and a scenario for every outlined attribute. Not played in game: the blocks do not exist yet, and most scenarios need a node command the port does not have.
Files: planning/mods/thaumrust_3.contract/arcane_bore.json, planning/mods/thaumrust_3.contract/arcane_bore_base.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 21 scenarios added, none run in game (the blocks do not exist, so none has been seen to fail either); cargo test passes, but it covers the empty crate, not these scenarios
E2E: dry-run pass
CHECKS: contract-check lists only 'in the contract, not in the port' for both blocks; test-gaps names neither (it exits 1 for other blocks' missing facts).
UNTESTED: the GUI's half-size text (Width, Speed, Fortune...) and the 16x16 nearly-broken mark from (184, 0): no outlined attribute and no text step; the head's swing, beam, vortex and sounds: client only; the outline growing toward the bore's face while a wand is in it (BlockWoodenDevice:163-177): the shape field holds the default state only.
ASSUMPTIONS: 'thaumrust_3 node add x y z level base', 'node clear x y z' (removes every node that serves the position) and 'node level x y z' (level of the nearest one) are MY invention, not from the Java. Tools are reached as container.0 (wand) and container.1 (pickaxe); block data shows them as normal items. faces names the whole Bore.png: both blocks are drawn by a model. Hole counts (21; 80 to 97 with Potency III) come from simulating the spiral in findNextBlockToDig.
e2e_actions.json: the four bore drafts are checked (the bore stands on its base, not on a chest); the drafts for research_table, hungry_chest and infusion_altar came from the same command and are left marked. The other contract folder was not opened.

## Resolution

### 2026-12-27T23:20:46Z · @conductor

Contract A written for arcane_bore and arcane_bore_base: every field, and a scenario for every outlined attribute. Not played in game: the blocks do not exist yet, and most scenarios need a node comma
