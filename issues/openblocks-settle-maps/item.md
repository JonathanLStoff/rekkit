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

# openblocks: settle contracts: empty_map, height_map, cartographer

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 1 to 18 in planning/mods/openblocks.groups.md win.
7. Blocks: both files have the keys `gui` and `energy` and the machine proofs of the page's section "Facts and machine proofs". An open or closed screen is checked with `ctl screen`, as the page shows, never with `ctl menu`.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: empty_map, height_map, cartographer
Files: planning/mods/openblocks.contract/empty_map.json, planning/mods/openblocks.contract_b/empty_map.json, planning/mods/openblocks.contract/height_map.json, planning/mods/openblocks.contract_b/height_map.json, planning/mods/openblocks.contract/cartographer.json, planning/mods/openblocks.contract_b/cartographer.json

## Comments

### 2026-12-30T02:19:17Z · @test-smith

[test-smith] done: empty_map, height_map and cartographer settled in both contract folders: same facts, one scenario set split across the two files (19 scenarios); compare has no DIFFERS for these names; check_steps prints 19 scenarios.
Files: planning/mods/openblocks.contract/empty_map.json, planning/mods/openblocks.contract_b/empty_map.json, planning/mods/openblocks.contract/height_map.json, planning/mods/openblocks.contract_b/height_map.json, planning/mods/openblocks.contract/cartographer.json, planning/mods/openblocks.contract_b/cartographer.json
STATUS: done. TESTS: 19 scenarios in total (empty_map 4: A 3, B 1; height_map 3: A 2, B 1; cartographer 12: A 8, B 4), pass/fail not run (no game). E2E: not run (cargo test, e2e-gen and e2e-mod were not run because the brief for this bead says build nothing and run no e2e target). Each scenario lives in one file only; the attributes list and the java, sprite, max_stack, durability and use facts are the same in both files of each name.

DECISIONS (Java line that decided each):
1. empty_map sprite and height_map sprite: openblocks/textures/items/empty_map.png and height_map.png (writer A). The jar has assets/openblocks/textures/items/empty_map.png and height_map.png (height_map.png also has a .mcmeta); emptyMap.png and heightMap.png are not in the jar. OpenBlocks.java:586 and :588 register textureName height_map and empty_map.
2. cartographer use: writer A's text (creative keeps the stack, survival takes one, server spawns EntityCartographer; no sound). EntityCartographer and ItemCartographer func_77659_a :44-58.
3. cartographer: B's nested entity key removed (not a schema key); its facts sit in java and in entity_id 705, size [0.2, 0.2], tracking_range 64 (A's keys). B's attributes_values and drops removed. B gets the attributes list (the features text word for word, 3 item lines and 5 entity lines), which it lacked.
4. empty_map scenario 'carries its scale': regex Scale\\W+2\\b never matched Scale:2b (no word boundary after a digit that has a letter after it); now Scale\\W+2(?![0-9]).
5. height_map clone recipe: the 1200-tick wait is removed. MapCloneRecipe.java requires data.isValid() (not a stub) of the height map. MapDataManager.createNewMap (MapDataManager.java:37-44) stores new HeightMapData(id, false), so the record is valid at the upgrade itself (EntityCartographer.java:174 upgradeToMap). The recipe runs right after the cartographer click. Both files had the same recipe: one kept (A's), the B copy deleted.
6. Mapping time for a scale 0 map, for the cartographer_mapping name and for the record of this one: MapDataBuilder.createJobs gives 4 x 4 = 16 chunk jobs (scale 0: 16 pixels per chunk, 64 / 16 = 4 chunks per side); EntityCartographer.java:55 countdown starts at 5, :102-104 runs a job when countdown-- <= 0 and resets it to 5: one job every 6 ticks, so the 16th job runs at tick 96. No scenario waits for it: the record and the job bits are not readable by any step (the record shows only in a tooltip), so the only mapping check would be a wait that proves nothing. Not a long scenario, so no wait in either file.
7. empty_map recipe (Config.java:772): shaped ' m ', 'mcm', ' m ' with m = map_memory and c = map_controller, result createMap(0). Writer A's grid (slots 1,3,5,7 memory, 4 controller) is right. Not the MapResizeRecipe (its own feature map_resize_recipe).
8. cartographer any-hit scenario: A's check 'execute if entity ... expect Test passed' could not pass on Minecraft's output; replaced by data get entity on the dropped cartographer item, expect height_map (the MapItem is in its tag: writeOwnDataToNBT, EntityCartographer.java:137-144). Writer B's hit scenario had the use text as its covers: now the any-hit text (the attribute it proves). Both drop scenarios cleaned up with kill of items within 6 blocks.
9. Duplicates removed: empty_map: B's scale 2/3 check (A kept), B's upgrade (A kept), B's recipe (A kept). height_map: B's hold damage 0 check (weak: expect_item after hold can not fail), A's hold damage 3 (B's give 64 is stronger), B's clone (A kept). cartographer: A's creative use (same as B's), A's survival use (B kept), B's 'without sneaking' with an empty map (A's height map version kept), B's 'sneaking empty hand' (A's height map version kept; the empty-map take-back is in empty_map's upgrade scenario), B's drop with an empty map (A's hit scenario kept), B's 'any order' recipe (A's kept: only one order is run; a shaped recipe with base then eye is not ruled out).
10. The spawn position scenario (A) reads Pos right after use_item with no wait: if the cartographer moves in its first tick the check could fail; not verified (no game). The first line of the Java in EntityAssistant.setSpawnPosition is at :117-119.

UNTESTED (no step can read it, or the port's client is needed):
- empty_map: creative list holds four stacks (no step reads the creative tab); tooltip Scale 1:N (client tooltip, not readable); the scale of the new record made by upgradeToMap (the record is only read by a tooltip).
- height_map: registered with no creative tab (never in the creative list) and no durability (no step reads it; H1 proves the damage only); tooltip when the record is valid and when it is empty (client tooltips; the empty-record request has no visible result); clone recipe result has the same map id (only count 2 is checked; a damage read would need the id).
- cartographer: tracking range 64, update frequency 8, velocity updates on, collidable (entity tracking is not readable; only the summon and find by id are); no health and second hit does nothing (the entity is gone after one hit; no step reads health); the drop 0.5 blocks up (not read); starts mapping at the chunk corner (mapping state and jobs are not readable: left to cartographer_mapping); the render parts (only a photo difference is checked, not body, base, arms or eye).

NOT MEASURED BY A STEP but in both files: sound (none in the original's use).

THE OTHER FOLDER: I read both writers' folders for these three names, as the ticket allows; nothing else of the mod was opened.

## Resolution

### 2026-12-30T02:19:17Z · @conductor

empty_map, height_map and cartographer settled in both contract folders: same facts, one scenario set split across the two files (19 scenarios); compare has no DIFFERS for these names; check_steps pri
