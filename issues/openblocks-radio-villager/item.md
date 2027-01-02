---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-radio-villager
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-config-table']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Radio villager trades on profession 6156

The trade handler for profession 6156 (config radioVillagerId; -1 disables): for each music disc (the tag minecraft:music_discs) with chance 0.01 buy 7-14 emeralds and sell the disc when radioVillagerRecords is true; with chance above 0.5 buy one emerald for a note_block; with chance above 0.25 or when the list is empty buy 3-6 emeralds for a jukebox. Chances are drawn from an injected random source so tests can fix them. The trades go on the engine's villager trade hook: check it with make hook-find; a missing hook is a follow_up 'horizon: ...', not a workaround. The profession id question is in the spec's Open questions. Done: hook tests for the chances, the empty-list rule and the -1 switch pass; make check-mods MOD=openblocks is clean.

Size: ~100k tokens.
Covers: radio_villager
Read first: spec Radio villager, Tags and vanilla names
Java: RadioVillagerTradeManager:15-42
Files: mods/openblocks/hooks/src/base/radio_villager.rs

## Comments

### 2026-12-30T02:47:44Z · @hook-engineer

[hook-engineer] partial: The profession openblocks:radio and its trades are written, forwarded and unit-tested; not checked in the game, and how a villager gets the job is my choice and needs a decision.
Files: mods/openblocks/hooks/src/base/radio_villager.rs, mods/openblocks/hooks/src/lib.rs
TEST: hooks-cargo test passes (5 tests here: chances, empty-list rule, price ranges, -1 switch); check-mods clean. clippy reports nothing in this file, but the crate's clippy run fails on base/game_rules.rs (see openblocks-game-rule). The hook code itself (entity_interact, the registration) only compiles; no test runs it.
HOW: register_villager_professions declares openblocks:radio when radioVillagerId is above 0. At a right click, a radio villager without offers gets its own, drawn from the level's random. Discs are all items with a jukebox song (jukebox_song), because I found no minecraft:music_discs tag to read in the engine's sources.
NOT FROM A JAVA LINE: the jukebox as the job block; 7 uses an offer (from my knowledge of 1.7.10); 1 villager experience a trade; no player experience and fixed prices.
LEFT: 1. In the game: the mod loads with the profession (the engine refuses a bad workstation at world entry; whether it accepts the vanilla jukebox is not checked), a villager summoned with it opens its trades at the first click. 2. agent-gate was not run.

### 2026-12-30T03:04:21Z · @hook-engineer

[hook-engineer] partial: A music merchant gets one drawn trade at first and one more draw for each new level; its scenario passes in the game. The skin and the trades of higher levels were not looked at there.
Files: mods/openblocks/hooks/src/base/radio_villager.rs, mods/openblocks/asset-map.json, mods/openblocks/content/assets/openblocks/textures/entity/villager/profession/radio.png, mods/openblocks/content/assets/openblocks/textures/entity/villager/profession/radio.png.mcmeta
PLAYED: radio_villager 1 of 1 (run base1, --drawn). TEST: hooks-cargo test 18 passed, clippy clean.
HOW: each level draws a new list and keeps one entry; the levels served are saved on the villager, and a new level gets its trade at the next click. If the villager sells that thing already, only the cheaper offer stays, so a level can bring no new trade. That rule is from my knowledge of 1.7.10, not from a line I read. A villager summoned with trades of its own keeps them. The jukebox stays the job block. A trade still gives 1 villager experience; the engine's levels go by experience, so later levels take many trades.
SKIN: king-ish.png with the pixels x 32-63, y 0-17 cleared, because today's villager draws a hat there and, from my knowledge, the 1.7.10 one did not; the mcmeta hides the biome's hat. The note in asset-map.json says so. Zombie villagers get no skin of their own.
LEFT: 1. look at the skin in the game; 2. a villager at level 2 or more, clicked, and again after a relog; 3. the title Music Merchant on the trade screen.

### 2026-12-30T03:04:21Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T03:10:16Z · @conductor

Done: one trade at level 1, two at level 2, kept after a relog; skin and trade screen seen.
