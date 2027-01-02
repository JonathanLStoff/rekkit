---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-7
labels:
- ticket
- step:7
- mod:oxidized_shards
- role:hook-engineer
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: no sky light in the End, no leak, signal after crowd

Findings of the parity recheck. Spec: "Soul cage spawn rules", "Soul cage block entity" (corrected today). Java: DIR=D:/Programming/rekkit/assets/decompiled/soulshards.

1. BLOCKER, hooks/src/cage.rs `Spot::sky_light`: the End has no sky light for these rules. Horizon's End has it at full strength (horizon-world dimension_type.rs:274), so an enderman cage of tier 1 to 4, which works only in the End, makes nothing in the open. Return 0 in minecraft:the_end, for the darkened and the full light. Unit test: an enderman passes in the open End, a cow on grass there does not.
2. hooks/src/cage.rs `LIVE`: the entry of a cage that is broken, or whose chunk or level unloads, stays until the process ends. Drop it then (universal rule 1 of planning/classic-bug-policy.md: no leaks).
3. src/cage.rs `Cage::tick`: `TESoulCage#g` looks at the missing kind (85-87) and the full crowd (90-93) before the signal (100), so a tier 5 cage under a signal with a full crowd loses that tick too. The hooks must then count the crowd for such a wave without spawning. src/cage.rs is yours for this.

Files: mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/src/cage.rs
Compile and test the hooks crate with make hooks-cargo MOD=oxidized_shards CMD=test.
Done when: make agent-gate MOD=oxidized_shards passes. Playing it is step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T20:21:27Z · @hook-engineer

[hook-engineer] done: The End reads no sky light for the spawn rules, a cage's memory entry goes with its block, chunk or level, and a silenced tier 5 wave still loses its tick to a full crowd. Also removed chrono, which made the gate fail. Not played.
Files: mods/oxidized_shards/src/cage.rs, mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/hooks/Cargo.toml, mods/oxidized_shards/hooks/Cargo.lock
STATUS: done
HOOKS: Spot::sky_light -> 0 in minecraft:the_end (the darkened and the full light both read it). block_changed -> forgets a cage whose block was replaced (compares the blocks first, then acts only on oxidized_shards:soul_cage). chunk_unload -> forgets the cages of that chunk. level_unload -> forgets the cages of that level (a closing world does not tell its chunks' unloads). pre_remove_side_effects was not used for this: it tells no dimension. Cage::tick now gives a wave under a signal too; Wave::next_try gives it no try but loses it when the crowd is full, and a missing kind loses it as well.
DECISION: the 200-mob cap (the port's own) is not counted for a silenced wave, as it adds no mobs; the spec's 'all three' are the player, the crowd and the kind.
BEYOND THE TICKET: packaging refuses chrono in a hooks crate, so check-mods and agent-gate failed before any of this ticket's code was looked at. chrono served only the bat season's date; that is now worked out from std's clock, so it is the UTC date and not the computer's local one: the season's two edges shift by the time zone's hours.
TESTS: 59 hooks tests pass, among them an enderman passing and a cow failing in the open End at tiers 1 to 4 (the other way round in the Overworld). The unit tests cover the chunk and level forgetting on a list; the three hooks' wiring is compiled but has not been run in the game.
GAPS: horizon: the computer's local date or time zone
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass

## Resolution

### 2026-12-28T20:21:27Z · @conductor

The End reads no sky light for the spawn rules, a cage's memory entry goes with its block, chunk or level, and a silenced tier 5 wave still loses its tick to a full crowd. Also removed chrono, which m
