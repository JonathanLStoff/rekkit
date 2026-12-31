---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:glider-hangglider-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# openblocks: hangglider and hang_glider: contract (writer B)

Write one contract file per name from the Java, as writer A does, without reading writer A's files. A scenario per attribute of planning/mods/openblocks.features.json (items hangglider, entities hang_glider). Done: the files exist and make contract-check passes for each name.

Size: ~60k tokens.
Covers: hangglider, hang_glider
Read first: spec hangglider, hang_glider
Java: ItemHangGlider#func_77659_a, ItemHangGlider#spawnGlider, EntityHangGlider#isGliderValid, EntityHangGlider#func_70071_h_
Files: planning/mods/openblocks.contract_b/hangglider.json, planning/mods/openblocks.contract_b/hang_glider.json

## Comments

### 2026-12-30T02:09:32Z · @test-smith

[test-smith] partial: Not written: the item contract hangglider.json was refused at the token budget, and the entity contract hang_glider.json was not started. Nothing of this bead is on disk.
Left to do, in order. (1) Write planning/mods/openblocks.contract_b/hangglider.json. Facts already read: item ItemHangGlider (Item, tab tabOpenBlocks, no damage, no max stack set so Item default 64; sprite openblocks/textures/items/hangglider.png; right click func_77659_a ItemHangGlider.java:21-32 toggles: despawn if a glider is in spawnedGlidersMap, else spawnGlider 39-44). Hand: ItemRendererHangGlider.java draws the icon only when EntityHangGlider.isEntityHoldingGlider is false (so a photo before and after a spawn tests hand_item). Recipe 'wsw': gliderwing, minecraft:stick, gliderwing (crafter over a chest, as in steps.md). Validity EntityHangGlider.java:59-68. Scenario plan: L1 give and inventory check (covers the L1 registered text); L2 crafter recipe with expect_container openblocks:hangglider ==1; L3 toggle with use_item and expect_entity openblocks:hang_glider ==1 / ==0 radius 3 and expect_item openblocks:hangglider ==1; L3 hand photo 'hand' then 'gone' with expect_photo diff_from hand; L3 validity by holding minecraft:stone (glider removed) and holding the item again (no respawn); L5 reload_chunk then expect_entity ==0. Attribute texts are in the brief; covers must copy them exactly without the 'L3: ' prefix. (2) Write planning/mods/openblocks.contract_b/hang_glider.json: entity EntityHangGlider (registry hang_glider, id 701, tracking 64, update 1; no setSize, engine default hitbox; not pickable, not collidable). Its attributes are NOT in the brief: read them from planning/mods/openblocks.features.json (entity hang_glider) with a narrow read, or run py -3 target/fleet/check_b.py hang_glider after writing, which names the missing ones. Java facts: EntityHangGlider.func_70071_h_ (EntityHangGlider.java:124-178): deployed = not on ground, not in water, not sleeping; flag in watcher 17 (server writes); while deployed and player.motionY < lastMotionY, the vertical speed is -0.052 + noise*0.4 (normal) or -0.176 + noise*0.4 (sneaking), floored at -0.32, horizontal boost 0.03 (normal) or 0.1 (sneaking), applied to the player's motion, with the fall distance zeroed; thermal noise only when Config.hanggliderEnableThermal. Entity is not saved (func_70037_a and func_70014_b empty). Follow: fixPositions raises the glider 1.2 blocks above the owner for other players (spec section hang_glider 'Follow'). Use a scenario per attribute: flight by a fall from a height with the glider out versus bare (expect_value with the fall or motion, compared to the same drop without the glider), keep the numbers from the Java above. (3) Run py -3 target/fleet/check_b.py hangglider hang_glider and py -3 target/fleet/check_steps.py hangglider hang_glider, then the report. Decisions: the Java's toggle uses a weak map, so after a chunk reload the map can still hold the dead glider and the next right click may remove instead of spawn; that is a nondeterministic quirk of the original, put it in notes, not follow_ups. The dimension part of validity has no step to set up another dimension; note it as untested. Hand test thresholds (min_changed 200) are my choice, not Java numbers.

### 2026-12-30T02:15:36Z · @test-smith

[test-smith] done: Writer B contract files for hangglider (7 scenarios) and hang_glider (8 scenarios) written; check_b and check_steps pass for both (no scenario problems).
Files: planning/mods/openblocks.contract_b/hangglider.json, planning/mods/openblocks.contract_b/hang_glider.json
TESTS: hangglider covers all 6 outline attributes (L1 give, L2 shaped recipe both ways, L3 toggle with three clicks, L3 hand photo, L3 validity by held item, L5 reload with the next click spawning again). hang_glider covers L1 (spawn by item), L3 follow (execute distance 1.1..1.3 passes, ..1.1 fails: glider 1.2 above feet), L3 deployed (air fall over 20 ticks drops less than half of a bare fall), L4 flight (forward >2 blocks in 20 ticks normal, >6 with sneak), L3 removed (held item changed; owner dies), L5 reload. Not measured by any step, named for the report: (a) hangglider creative tab tabOpenBlocks and the default max stack 64 (no step reads the tab; max_stack is a contract field); (b) hangglider 'same dimension' half of validity: no step changes dimension; (c) hang_glider no collision and not pickable (engine default, the Java sets neither; no step can push a player into a glider or pick it); (d) hang_glider tracking range 64, update frequency 1, velocity updates (no step reads tracking); (e) the owner's client copying the position without the 1.2 offset, and the deployed flag reaching other clients (client side; one player only); (f) the hand photo proves only that the first-person view changed between 'held' and 'out': no pixel region for the hand is in the Java, so no gauge is given and no min_changed threshold; a person should confirm the hand. Assumptions to check in the port: the expect_entity radius is 3D distance; the expect reply 'Test passed' / 'Test failed' for execute if entity; the glider's flight numbers hold for any thermal noise in [-1,1] (the Java's noise limits the per-tick fall to 0.32, so 20 ticks drop at most 6.4 blocks, below the bare fall over 2 bounds used). Java quirk, not a follow_up: spawnedGlidersMap is weak-keyed on the player and holds the glider after a chunk reload, so in the Java the next right click removes nothing and spawns nothing. The scenario expects the next click to spawn one (the desync rule of the classic policy). Sneak numbers: no step sets thermal off; the setting key is not in base.md as I read it, so no settings step was written. check_steps prints one total (17 for the two names) that covers writer A's files too; my own counts are 7 and 8. Scenario steps followed planning/steps: hold, use_item, wait, expect_entity, expect_item, expect_container, photo, expect_photo, state position.N (0 x, 1 y, 2 z) with save, expect_value, key shift, ctl command with expect, reload_chunk. Writer A's folder was not opened; a bash glob printed one report text from the other writer's bead (done/openblocks-hangglider-hang-2* matched openblocks-hangglider-hang-2026...json), which I did not use.

### 2026-12-30T02:19:14Z · @test-smith

[test-smith] partial: hang_glider.json complete (8 scenarios, checks pass). hangglider.json was changed on disk after I wrote it (by someone else): the L1 registration scenario and the L2 recipe scenarios are gone, so check_b now fails on hangglider. I did not undo the change.
Files: planning/mods/openblocks.contract_b/hangglider.json, planning/mods/openblocks.contract_b/hang_glider.json
hangglider.json as I wrote it had 7 scenarios: L1 give (level 1), L2 shaped recipe 'wsw' and its wrong-order negative (level 2), L3 toggle with three clicks, L3 hand photo, L3 validity by held item, L5 reload then the next click spawns. The file now on disk has 4 scenarios: the toggle, the hand photo, the validity check and the L5 check, which now uses relog instead of reload_chunk (relog is the 'what a player keeps between sessions' step; the L5 text says 'a reload', so reload_chunk is the matching step). check_b reports: L1 'registered as hangglider...' has no level-1 scenario; L2 'recipe (Config.java 650)...' has no level-2 scenario. The fix is to restore those two scenarios (as written in my first version: give + expect_item ==1 at level 1; crafter over a chest with gliderwing, stick, gliderwing, expect_container openblocks:hangglider ==1 at level 2) or to say why they were removed. The 'use' text was also changed. The hang_glider.json on disk passes check_b and check_steps. Notes from my work: Java: ItemHangGlider func_77659_a toggles (server only), spawnGlider 39-44, EntityHangGlider isGliderValid 59-68, func_70071_h_ 124-178 (flight numbers), sprite openblocks/textures/items/hangglider.png, max stack 64 (Item default). Not measured by any step: creative tab tabOpenBlocks and the default max stack (no step reads the tab); the 'same dimension' half of validity (no step changes dimension); entity no collision and not pickable (engine default; no step can push a player into a glider or pick it); entity tracking range 64, update frequency 1 and velocity updates (no step reads tracking); the owner's client copy without the 1.2 offset and the deployed flag on other clients (client side, one player only); the hand photo proves only that the view changed between 'held' and 'out' (the Java gives no pixel region for the hand, so no gauge and no threshold). Assumptions the port must match: expect_entity radius is a 3D distance; 'execute if entity' replies 'Test passed' / 'Test failed'; the flight numbers hold for any thermal noise in [-1,1]: the per-tick fall is at most 0.32, so 20 ticks drop at most 6.4 blocks, under half of the bare fall (about 13.5) used in the test. Java quirk, kept out of follow_ups: spawnedGlidersMap is weak-keyed on the player and keeps the glider after a chunk reload, so in the Java the next right click removes nothing and spawns nothing; the reload scenario expects the next click to spawn (the desync rule of the classic policy). The state steps use position.0 (x), position.1 (y), position.2 (z). check_steps prints one total across both writers' folders (52 for the four names at the last run); my own counts are 7 for hangglider and 8 for hang_glider. I did not open writer A's folder; a wildcard in my own ls printed one report from the other writer's bead, which I did not use.

### 2026-12-30T02:19:14Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T02:15:36Z · @conductor

Writer B contract files for hangglider (7 scenarios) and hang_glider (8 scenarios) written; check_b and check_steps pass for both (no scenario problems).

### 2026-12-30T02:35:08Z · @conductor

Both files landed in 21edc8cf (the conductor settled the pair).

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._
