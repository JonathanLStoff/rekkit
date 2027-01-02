---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: leftovers of the review repairs (clippy, sprinkler's support rule, /dev/null click, three luggage tests)

## Description

## Comments

### 2026-12-31T09:40:58Z · @domain-builder-pro

[domain-builder-pro] done: All four points are in; /dev/null follows the Java, which is narrower than the brief: only who may not build reaches the screen by a click on a block. Last build native-050b304-e0ec7fdf6061.
Files: mods/openblocks/src/crane/carried.rs, mods/openblocks/src/base/carries.rs, mods/openblocks/src/machines/sprinkler.rs, mods/openblocks/hooks/src/machines/sprinkler.rs, mods/openblocks/hooks/src/gadgets/devnull.rs, planning/mods/openblocks.contract/zz_fix4.json
STATUS: done
FILES: see files
TEST: make agent-gate MOD=openblocks passed; cargo test (domain) 896 pass, clippy -D warnings clean; make hooks-cargo test 44 pass, clippy clean.
1 CLIPPY: std::slice::from_ref in drops_as_all_it_was_made_of.
2 SPRINKLER: BlockSprinkler#canPlaceBlockOnSide -> OpenBlock#isOnTopOfSolidBlock (515-517) -> isNeighborBlockSolid (293-298) -> World.isSideSolid: the same question, so the shared rule is used and the copy and its test are gone; frosted ice and a pipe of another mod added to the tests of base/carries. Changed for players: other mods' blocks with a full top that are no opaque cube no longer carry a sprinkler.
3 /dev/null, NOT AS THE BRIEF SAYS: the brief expects the screen on any spot where the held block cannot go. ItemDevNull#onItemUseFirst (61-83, line 78) runs before func_77648_a and returns true, which ends the click, when canPlaceEntityOnSide is false (spot taken, a player in the way, a cactus on stone). So func_77648_a gives back false only where the block fits but the player may not edit (canPlayerEdit: adventure mode), and at the old top layer 255. Built: in adventure mode a sneaking click where the block fits opens the screen; no room, empty, or a non-block item ends the click, in every mode. That onItemUseFirst ends the click for good is from the spec (gadgets.md 155) and knowledge of Forge 1.7.10; the game's own source is not in the repo. Layer 255 is not ported.
 The engine sends a use in the air after each click on a block of who may not build, so the server notes such an ended click for two ticks.
4 LUGGAGE: three 'fx9 fix' scenarios clear or build their ground, kill foreign items and count only tagged ones (lava).
GAME: build 1 (native-050b304-6a50b2f76a2d) fx9b 18/18: each luggage trial 3 times as written and 3 times with a stone hill built round the plot first. fx9a (build 1) 1/4, led to the note above. Build 2: fx9c drawn 4/4 (/dev/null), fx9e 7/8 (three luggage trials once more; the eighth was my trial's mistake, a click on a hopper opens it), corrected and played in fx9g 1/1; fx9f drawn 4/4 (older /dev/null). fx9d was cut off by my own time limit after 9 older scenarios, no report from it, so it counts for nothing.
DEFERRED: nothing.
NOT PROVEN: a second player on a server in adventure mode; a /dev/null in the off hand.
CORE-NEEDS: none

## Resolution

### 2026-12-31T09:40:59Z · @conductor

All four points are in; /dev/null follows the Java, which is narrower than the brief: only who may not build reaches the screen by a click on a block. Last build native-050b304-e0ec7fdf6061.
