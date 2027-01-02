---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:2
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: settle the contracts' last differences

Two writers wrote each contract, in `planning/mods/thaumrust_3.contract/` (A) and `.contract_b/` (B). You are the third: open both, settle what they disagree on from the Java, and write the same right value in both files. You own these files in both folders only.

1. `crucible.json`: both say an item without aspects is swallowed, as the original does. Decided: it is thrown back whole with the pop sound. Change the scenario and any fact or note that says otherwise, so that each file proves the player gets the full stack back and no aspect is added; its `covers` names 'throws back items that have no aspects'.
2. `arcane_worktable.json` `gui.slots`: the order the container adds them (ContainerArcaneWorkbench).
3. `config.json` `defaults`: same content in two forms? Keep A's form in both; correct any value that differs from Config.
4. `empty_space.json` `faces.all`: tunnel.png or ss_core.png#255 (BlockHole and its renderer, TileHoleRenderer if there is one).
5. `magic_mirror.json` `shape` and `faces`: the shape as `/setblock` places the block's default state (BlockMirror#setBlockBounds...); faces with the keys that are really drawn.
6. `research_table.json` `facing` (BlockTable) and `multiblocks`; `infernal_furnace.json` and `infusion_altar.json` `multiblocks`: one list with one entry per structure, A's fields, with whatever only B has added to it. No test either writer had may be lost.
7. The wizard villager's profession id is `thaumrust_3:wizard` everywhere (`wizard_tower.json`, `wizard_villager.json`: facts and scenarios).

`facts.a` and `facts.b` hold the two writers' own facts: leave them, except where an item above names one.
Done: `make contract-compare MOD=thaumrust_3` prints no DIFFERS, both folders pass the dry run, and your report says for each item which writer was right and the Java line that shows it.

## Comments

### 2026-12-28T03:08:01Z · @test-smith

[test-smith] done: All seven differences settled in both folders; contract-compare reports 0 differences, cargo test and both dry runs pass.
Files: planning/mods/thaumrust_3.contract/crucible.json, planning/mods/thaumrust_3.contract/arcane_worktable.json, planning/mods/thaumrust_3.contract/config.json, planning/mods/thaumrust_3.contract/empty_space.json, planning/mods/thaumrust_3.contract/magic_mirror.json, planning/mods/thaumrust_3.contract/research_table.json, planning/mods/thaumrust_3.contract/infernal_furnace.json, planning/mods/thaumrust_3.contract/infusion_altar.json, planning/mods/thaumrust_3.contract/wizard_tower.json, planning/mods/thaumrust_3.contract/wizard_villager.json, planning/mods/thaumrust_3.contract_b/crucible.json, planning/mods/thaumrust_3.contract_b/arcane_worktable.json, planning/mods/thaumrust_3.contract_b/config.json, planning/mods/thaumrust_3.contract_b/empty_space.json, planning/mods/thaumrust_3.contract_b/magic_mirror.json, planning/mods/thaumrust_3.contract_b/research_table.json, planning/mods/thaumrust_3.contract_b/infernal_furnace.json, planning/mods/thaumrust_3.contract_b/infusion_altar.json, planning/mods/thaumrust_3.contract_b/wizard_tower.json, planning/mods/thaumrust_3.contract_b/wizard_villager.json
STATUS: done
TESTS: 1 scenario added to infernal_furnace.json in both folders; 4 rewritten (both crucible ones, B's two cake ones); cargo test passes. None was played in a game: the port has no such blocks yet.
E2E: dry-run pass for both folders. The harness only reads .contract/, so B's ten files were put there for one dry run (90781 steps) and A's were put back and compared byte for byte (90723 steps).
1 crucible: A and B both read the Java right (swallowed: getBonusTags never returns null, so TileCrucible#attemptSmelt:246-250 never runs), but the ticket decides otherwise. Both now prove a stack of 12 / 16 leaves the boiling crucible whole and reaches the player, with rock, magic and crystal unchanged and a cobblestone still melting afterwards. The java field says it departs from the original.
2 arcane_worktable gui.slots: A. ContainerArcaneWorkbench:16-23 adds output, wand, then grid. B's 300-310 slot numbers were renumbered to match (output 309 to 300, wand 310 to 301, grid 300-308 to 302-310).
3 config defaults: every value both had matches Config:390-455. A lacked backup_interval 60 and backup_files 10 (Config:396, 399), which B had; A's form in both now.
4 empty_space faces: A, tunnel.png (TileHoleRenderer:13, 555-584). BlockHole:31-37 does give sprite 255, but its 256 pixels are all fully transparent.
5 magic_mirror: shape A, metadata 0 is [0,15,0,16,16,16] (BlockMirror#setBlockBoundsForBlockRender:218-219). faces B, `all`: TileMirrorRenderer:612 passes drawSidesAndBottom=true, and UtilsFX#renderItemFromTexture:286-365 draws front, back and the four edges from sprite 112.
6 research_table facing: A, none. BlockTable#a:43-50 stores only 0 or 1 for a placed table; metas 2-5 come from ItemInkwell:34-48 and point at the other half. multiblocks: A's entry plus B's checks in all three. B's other furnace build (bars west, Adept wand with exactly 100 vis, top corner broken) could not fit in one entry, so it is the added scenario. B's altar break of the north-east part and its exact 25 vis are not in the merged entry; scenarios in the files already mine each of the four parts, and B's build the altar with 25 vis.
7 wizard: thaumrust_3:wizard in facts, scenarios and B's note (26 places changed; facts.b was wrong in both copies).
Also corrected, a contradiction the compare does not show: B said a cake leaves its buckets in the grid. A is right, they go to the player's inventory first (SlotCraftingArcaneWorkbench:39-45, SlotCraftingInfusionWorkbench:58-64). Changed in B's arcane_worktable and infusion_altar.
UNTESTED: the pop sound (no step hears a sound); that no aspect other than rock, magic and crystal is added (no command reads the total).

## Resolution

### 2026-12-28T03:08:01Z · @conductor

All seven differences settled in both folders; contract-compare reports 0 differences, cargo test and both dry runs pass.
