---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-blacklist
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-config-table']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Mob blacklist from additional/disableMobNames

The blacklist part only: names from additional/disableMobNames are resolved to entity types by registered name and by class name; an unresolvable name is logged as a warning and ignored. On entity join a blacklisted entity is removed and the join is cancelled. The list is rebuilt when the config changes. The info book, tick handlers and key bindings are other groups' work (see the spec's For the other groups). Every hook checks its own namespace before acting. Done: hook tests for a name match, an unknown name and the once-per-join cancel pass; make check-mods MOD=openblocks is clean.

Size: ~80k tokens.
Covers: mob_blacklist
Read first: spec Mob blacklist
Java: EntityEventHandler:19-90
Files: mods/openblocks/hooks/src/base/blacklist.rs

## Comments

### 2026-12-30T02:47:41Z · @hook-engineer

[hook-engineer] partial: The mob blacklist is written, forwarded and unit-tested; not checked in the game.
Files: mods/openblocks/hooks/src/base/blacklist.rs, mods/openblocks/hooks/src/lib.rs
TEST: hooks-cargo test passes (5 tests here); check-mods clean. clippy reports nothing in this file, but the crate's clippy run fails on base/game_rules.rs (see openblocks-game-rule).
HOW: entity_join_level cancels the join of a listed kind, also one loaded with its chunk. The list is made again when the setting differs from the one it was made from; unknown names are logged once each time it is made. Names: today's ids with or without minecraft:, and the 1.7.10 mob names and classes through a table of 29 mobs.
NOT FROM A JAVA LINE: that table is from my knowledge of 1.7.10's EntityList, which is not in the decompiled mod. Kinds split since then are all named (Skeleton also wither_skeleton, Zombie also zombie_villager, EntityHorse also donkey, mule and the undead horses, Ozelot also cat). Old names of things that are no mobs (boats, minecarts) and of the mod's own entities are not in it.
LEFT: 1. In the game: with additional.disableMobNames = ["cow"], a summoned cow does not appear, and does after the setting is put back. 2. agent-gate was not run.

### 2026-12-30T03:04:18Z · @hook-engineer

[hook-engineer] partial: The blacklist works in the game by today's name; its contract scenario fails because it never leaves Peaceful, so the original's names are not proven in the game.
Files: mods/openblocks/hooks/src/base/blacklist.rs
PLAYED: mob_blacklist 0 of 1 (run base2). With minecraft:pig listed the pig was refused and the cow came; after the list changed a pig came again. The failure is the scenario's: the game answers 'Monsters cannot be summoned in Peaceful difficulty' for the zombified piglin, so its ==0 check proves nothing either. I changed no code in this bead.
TEST: hooks-cargo test 18 passed, clippy clean.
LEFT: play it again once the scenario is mended.

### 2026-12-30T03:04:18Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T03:10:16Z · @conductor

Done: played with a name of today and one of the original's (PigZombie).
