---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: gliderwing, beam, crane_engine, crane_magnet, line, map_controller

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 9 to 17 in planning/mods/openblocks.groups.md win.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: gliderwing, beam, crane_engine, crane_magnet, line, map_controller
Files: planning/mods/openblocks.contract/gliderwing.json, planning/mods/openblocks.contract_b/gliderwing.json, planning/mods/openblocks.contract/beam.json, planning/mods/openblocks.contract_b/beam.json, planning/mods/openblocks.contract/crane_engine.json, planning/mods/openblocks.contract_b/crane_engine.json, planning/mods/openblocks.contract/crane_magnet.json, planning/mods/openblocks.contract_b/crane_magnet.json, planning/mods/openblocks.contract/line.json, planning/mods/openblocks.contract_b/line.json, planning/mods/openblocks.contract/map_controller.json, planning/mods/openblocks.contract_b/map_controller.json

## Comments

### 2026-12-30T01:10:59Z · @test-smith

[test-smith] done: Settled gliderwing, beam, crane_engine, crane_magnet, line and map_controller in both contract folders: same top-level facts in both, recipe and registration scenarios split without duplicates; contract-compare shows no DIFFERS for these names; writer A's check and check_b.py name no placeholder or broken step.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/gliderwing.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/gliderwing.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/beam.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/beam.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/crane_engine.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/crane_engine.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/crane_magnet.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/crane_magnet.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/line.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/line.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/map_controller.json, D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract_b/map_controller.json
TESTS: 0 cargo tests added (contract mode); cargo test, make e2e-gen and make e2e-mod DRY_RUN=1 not run because the user said build nothing and run no e2e target. E2E: not run. The writers' files were regenerated from one script in target/fleet/scratch/openblocks-settle-base-1/gen.py; the facts and scenarios are the same in content, the A files now also carry the top-level facts and no 'for' keys. DIFFERENCES SETTLED: (1) Top-level facts id, name, java, sprite, max_stack, durability: A had none, B had them. Written into both: max_stack 64 from ItemOBGeneric.java line 10 (func_77625_d(64)); durability null because ItemOBGeneric sets no max damage; sprite openblocks/textures/items/<id>.png, present in the jar under assets/openblocks/textures/items/ for all six; java 'openblocks.common.item.ItemOBGeneric (MetasGeneric.<member>)' with the members gliderWing (MetasGeneric.java 15), beam (26), craneEngine (37), craneMagnet (46), line (74), mapController (81). (2) name of map_controller: B had 'Map Controller'; the jar's en_US.lang says item.openblocks.map_controller.name=Map Controller Module, so the name is 'Map Controller Module'. The others are the lang names: Glider Wing, Beam, Crane Engine, Crane Magnet, Line. (3) Registration scenario: A gave 65 with expect_item ==64; B gave 65 by command, expect_item ==65 (what the player carries, steps.md) and the inventory count 64. Kept B's, the A one is deleted. (4) Recipes: every shape, ingredient and result count in both files was checked against MetasGeneric.java: gliderWing ' sl/sll/lll' and 'ls /lls/lll' result 1 (lines 18-23); beam 'iii/b y/iii' and 'iii/y b/iii' result 2 (29-34); craneEngine 'iii/isi/iri' result 1 (40-42); craneMagnet 'biy/iri' and 'yib/iri' result 1 (48-54); line 'sss/bbb/sss' with string and slimeball, result 2 (77-78); mapController ' r /rgr/ r ' result 1 (84-86). The features' recipe texts match these word for word; no recipe number was changed. (5) Duplicate scenarios removed, the stronger kept: gliderwing A's shape one and mirror (B keeps both); beam B's shape one, shape two and two-black dyes (A keeps all three); crane_engine A's stick-in-redstone-slot (B's glowstone is the near miss for the same slot, kept) and B's shape positive (A keeps it); crane_magnet B's shape one and two (A keeps both); line B's cobblestone-in-slime-slot (A's string-in-middle is kept as the same proof); map_controller B's positive (A keeps it) and B's iron-ingot-for-gold (A's gold nugget kept as the stronger same proof). Every name's registration scenario is now in B only, and the recipe refusals are split across A and B; the other file's checks name these as covered elsewhere, as allowed. (6) covers: all texts checked against planning/mods/openblocks.features.json by the generator (L1 registration and L4 recipe lines), with the L-prefix removed. (7) No 'use' key: these are plain crafting materials and ItemOBGeneric declares no right-click; the meta class MetaGeneric was not read, so this is an assumption. NOT TESTED: the creative tab tabOpenBlocks in the registration covers is not a step the harness can check (it is in the Java at ItemOBGeneric line 11 and the port's creative tab); sprite and max_stack are checked by contract-check, not by a scenario. UNTESTED: none else. Decisions 9 to 17 in openblocks.groups.md do not touch these names; decision 1 (each material its own id) holds.

## Resolution

### 2026-12-30T01:10:59Z · @conductor

Settled gliderwing, beam, crane_engine, crane_magnet, line and map_controller in both contract folders: same top-level facts in both, recipe and registration scenarios split without duplicates; contra
