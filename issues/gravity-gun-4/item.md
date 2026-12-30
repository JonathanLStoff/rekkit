---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- mod:gravrust_gun
- step:4
- story
blocked_by: ['@gravity-gun-3-2']
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: 4 Check

## Description

## Comments

### 2026-12-29T05:10:48Z · @conductor

Parity pass (parity-critic, 2026-12-29): pass, no blocker. Handed to the hook-engineer: a held thing that changes level by itself is dragged back; a held block is brought along only past 10.5 blocks instead of 3.5; both copies could be saved if the server stops within a crossing; the kick's rise is not drawn; unknown item names in the settings are not reported. Accepted: own creative tab (every port has one), Christmas judged in UTC, a launched fireball gets no extra acceleration (flies on live, no engine call for it), a jukebox's disc and a hive's bees do not spill when their block cannot be set down (the original spilled inventories only).

### 2026-12-29T05:23:52Z · @hook-engineer

[hook-engineer] partial: The five parity findings are fixed: things taken to another level are let go, far held blocks are brought back, a server stop keeps one of a crossing's two blocks, the kick's rise is drawn, unknown names in the settings are warned of. A block in flight keeps its cargo through an operator's teleport. Not played yet.
Files: mods/gravrust_gun/hooks/src/crossing.rs, mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/hooks/src/held.rs, mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/kick.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/replaced.rs, mods/gravrust_gun/hooks/src/settings.rs, mods/gravrust_gun/hooks/src/travel.rs, mods/gravrust_gun/src/settings.rs
STATUS: partial (not played in the game). All five readings were right against spec and code.
1 travel.rs, held.rs: each tick the level in which holder and thing are together is noted. Found apart with no trip on record, the thing follows only if it is still in that level (the holder left); else it is let go, silently, where it is. By its doc, player_changed_dimension covers portals, /execute in ... run tp and respawns in another level; an End gateway stays in its level. The note does not depend on either hook.
2 hold.rs, held.rs: a held block more than 3.5 from the hold point is brought to the holder, at most once in 10 ticks (past 10.5, a teleport, at once). DIFFERENCE from the spec: its middle goes 0.3 under the holder's eyes, moved towards the hold point until it is 3.25 from it, not to the feet: from there it is out of reach again when looking up, and stuck in the floor.
3 crossing.rs, new replaced.rs: a mark on the old entity before the copy counts would leave a moment at which a stop loses both, because the two are in different levels and only one can be changed at a time. Instead server_stopping decides per pair: before the copy is confirmed the copy goes (its saved mark, as before), after it the old one is written to <world>/gravrust_gun/replaced.txt and removed at its first tick after a load. If the file cannot be written both stay and an error is logged. A crash without server_stopping is not covered.
4 kick.rs: a press is taken in at the end of its tick, after the halving: 0 to 10 in the next tick, then 5, 2.5.
5 src/settings.rs, hooks settings.rs: at the first server tick after the common file was read, one warning per name that names nothing (item, block, #tag, state), not repeated in the same game run.
Spiders: spiders.rs already says UTC in the comment of is_christmas; unchanged.
/execute in ... run tp of a block in flight: its cargo is kept in memory by UUID from its first tick, and given back at its first tick in the new level. Not covered: a server stop before that level has ticked it.
HOOKS: level_tick_post, general_entity_tick, server_tick (names), server_started and server_stopping (replaced.txt), client_tick_post (kick).
GAPS: none new; the teleport follow_up of gravrust-gun-block-2 stands.
CHECK: make agent-gate pass, make check-mods MOD=gravrust_gun pass, 107 hook unit tests and the gravity crate's tests pass. The version files changed by the checks (0.1.15), not by hand.
BY HAND:
1a) Hold a pig, /execute in minecraft:the_nether run tp the pig to a loaded place: it stays there, falls, no drop sound; a new grab works. Same with a chest with 5 diamonds: it comes down as a chest with 5 diamonds in the Nether, log 'given back: true'.
1b) Hold a pig, then a chest, and go yourself by /execute in ... run tp, Nether portal, End portal and the End's exit: it follows and is held.
2) Hold a chest, put a wall between it and you by walking round a corner until it is more than 3.5 from the hold point: it comes to you within 10 ticks. Turn quickly for some seconds: one gravrust_gun:block, one block_display. Drop it: 5 diamonds. Look straight up and down while holding: it hangs still.
3) Hold a chest, /execute in minecraft:the_nether run tp @s and stop the server within the next ticks, several times; load again and visit both levels: exactly one chest with its diamonds. When replaced.txt was written, it is gone after the old level ticked its block and the server stopped again.
4) Press attack with the gun, frame by frame: the hand rises over one tick, then settles. The photo scenarios of the kick again.
5) customFuelId = "a:b" and grabBlockListIDs = "nope, #no, oak_log[axis=w]": four warnings after the world opens, none again on saving the file.

## Resolution

### 2026-12-29T07:27:59Z · @conductor

First parity review passed; its findings are fixed and played.
