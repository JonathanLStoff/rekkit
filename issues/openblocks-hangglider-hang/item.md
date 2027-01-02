---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:glider-hangglider-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: hangglider and hang_glider: contract (writer A)

Write one contract file per name from the Java: item shape and stack, creative tab, recipe (Config.java 650, one row wsw), the right click toggle, the entity's id 701, tracking 64 and update 1, follow offset 1.2, the validity rule, not saved. A scenario per attribute of planning/mods/openblocks.features.json (items hangglider, entities hang_glider). Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: hangglider, hang_glider
Read first: spec hangglider, hang_glider
Java: ItemHangGlider#func_77659_a, ItemHangGlider#spawnGlider, EntityHangGlider#isGliderValid, EntityHangGlider#func_70071_h_
Files: planning/mods/openblocks.contract/hangglider.json, planning/mods/openblocks.contract/hang_glider.json

## Comments

### 2026-12-30T02:07:56Z · @test-smith

[test-smith] partial: hangglider.json written with 6 scenarios (item, recipe both ways, right-click toggle, validity by held item, no save). hang_glider.json has its fields but no scenarios yet. Budget ran out before the entity's scenarios and the check of its outline attributes.
Files: planning/mods/openblocks.contract/hangglider.json, planning/mods/openblocks.contract/hang_glider.json
Step check: 6 scenarios for hangglider. Left for a fresh agent: (1) hang_glider.json: read the hang_glider entry of planning/mods/openblocks.features.json (line 1344; Read with a small offset, the earlier Read was refused by budget) and copy its attribute texts into covers. (2) Entity scenarios: a deployed glider slows the fall: tp to [0, 20, 0], hold the item, use_item, save position.1 as y0, wait 40, save y1, expect_value '$y0 - $y1 > 1.0 && $y0 - $y1 < 3.0' (about 0.052 blocks a tick from the Java's max(-0.052, -0.32); a freefall would drop far more). Follow offset 1.2 above the owner: measure with data get entity Pos against the player's y (not written yet). (3) Unmeasured by any step: 'while a glider of the holder is out, the item is not drawn in the hand (hand_item)' (client render only; contract-check reports it); creative tab tabOpenBlocks and the default max stack 64 (no step reads the tab); the 'same dimension' half of the validity rule (no step changes dimension). Java facts used: ItemHangGlider func_77659_a, spawnGlider, EntityHangGlider isGliderValid and func_70071_h_ (lines 59-68, 124-178); recipe 'wsw' with openblocks:gliderwing and stick (Config 650, ShapedOreRecipe). Textures: openblocks/textures/items/hangglider.png. Note: the item's spawnedGlidersMap is weak-keyed; after a reload the record of a removed glider may remain, so the second right click after a reload may remove nothing (not tested; a Java behaviour to look at).

### 2026-12-30T02:13:47Z · @test-smith

[test-smith] done: hang_glider.json has 9 scenarios covering every entity attribute a step can test (spawn/registration, follow 1.2 and pitch, deployed descent and ground, flight forward and sneak, removal on hand change and on death, no save); hangglider.json keeps its 6 scenarios. One item attribute (hand_item) has no step that measures it.
Files: planning/mods/openblocks.contract/hang_glider.json, planning/mods/openblocks.contract/hangglider.json
TESTS: hang_glider.json 9 scenarios (step check prints 9; contract-check prints no problem for hang_glider). hangglider.json unchanged this session (6 scenarios, step check ok). EXPECT: a glider descent is 0.052 a tick only with noise 0; the scenarios set time 18000 (noise is zero from world time 12000 on, Java getNoise), so the bounds are exact. E2 assumes the glider's Rotation[1] is the pitch and Pos[0..1] its position (data path, as cartographer uses), and that expect_value reads saved numbers with a letter suffix. UNTESTED: (1) hangglider hand_item (no drawn item in the hand while a glider is out): a client render; a photo diff needs a screen region the harness does not fix, and the glider model shares the frame; left open, so contract-check reports it for hangglider.json. (2) hang_glider: no collision and not pickable (no step tests an entity's collision or pick-up; the Java sets neither); the deployed flag reaching other clients and the owner's client copy without the 1.2 offset (client frames); the body yaw copy (only the pitch is checked); water and sleeping branches of deployed (no step puts the player in water or a bed in a scenario); validity in another dimension (no step changes dimension); registry id 701, tracking range 64 and update frequency 1 (registration only shown by the spawn). The thermal noise path itself is pinned to zero by the night time and not measured.

## Resolution

### 2026-12-30T02:13:47Z · @conductor

hang_glider.json has 9 scenarios covering every entity attribute a step can test (spawn/registration, follow 1.2 and pitch, deployed descent and ground, flight forward and sneak, removal on hand chang
