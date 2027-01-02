---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-4
labels:
- ticket
- step:4
- mod:oxidized_shards
- role:hook-engineer
blocked_by: ['@oxidized-shards-fix-cage-rules']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: parity corrections, soul cage in the game

Corrections from the parity check, soul cage in the game. Spec: "Soul cage block entity", "Soul cage spawn rules", "Soul cage look".

1. hooks/src/cage_look.rs `shown`: draw the plain mob, never the special form: a wither skeleton cage shows a skeleton, a zombie villager cage a zombie (`TESoulCage#setMobType` 34-38 hands the renderer the name only). Remove what is then unused.
2. hooks/src/cage.rs: tell the cage when its crowd is full (its tick is then not counted; see src/cage.rs), and read what `Place` now asks for (peaceful, superflat, the season by today's date, lit TNT and falling blocks in the way). If Horizon cannot tell a superflat world, say so in the code and report `horizon: ...`.
3. hooks/src/cage.rs: the slime or magma cube that joins has the size that was tested.
4. hooks/src/cage.rs: the entity cap of tier 3 and up (spec, src/cage.rs): count living mobs with the cage mark within 128 blocks at any height, only when a wave is due. planning/classic-bug-policy.md 17 asks for it.
5. hooks/src/spawned_mobs.rs: a cage-made zombified piglin is always grown and rides no chicken. Only during the cage's own spawn; other piglins are untouched.

Files: mods/oxidized_shards/hooks/src/{cage,cage_look,spawned_mobs}.rs
Done when: make agent-gate MOD=oxidized_shards passes. Playing it is step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T19:43:33Z · @conductor

What src/ now offers (from oxidized-shards-fix-cage-rules): run_wave in hooks/src/cage.rs must pass &mut Wave, call wave.check_cap with the count of living cage-made mobs for which in_cap_range holds, then cage.end_wave(&wave) after the run; a missing mob kind also returns before count++ in TESoulCage#g 85-87, so its tick is not counted. Slime and magma cube: spawn_rules::slime_size(kind, width), set on the mob and returned from Spot's Place::slime_size. Place::is_flat and Place::is_bat_season(local month and day) need real readings; then drop the three defaults in the trait (src/spawn_rules.rs is yours for that).
Compile and test the hooks crate with make hooks-cargo MOD=oxidized_shards CMD=test (horizon/ is in the main checkout; plain cargo cannot find it). Java: DIR=D:/Programming/rekkit/assets/decompiled/soulshards.

### 2026-12-28T19:57:05Z · @hook-engineer

[hook-engineer] done: Soul cage in the game: plain mob shown, lost waves cost a tick, all spawn-rule readings real, slimes keep their tested size, 200-mob cap from tier 3, cage piglins always grown. Not played yet.
Files: mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/hooks/src/cage_look.rs, mods/oxidized_shards/hooks/src/spawned_mobs.rs, mods/oxidized_shards/hooks/Cargo.toml, mods/oxidized_shards/hooks/Cargo.lock, mods/oxidized_shards/src/spawn_rules.rs
STATUS: done
HOOKS:
- block_entity_tick (cage.rs) -> run_wave takes &mut Wave, asks check_cap (level all_entities: alive, marked, in_cap_range; only from tier 3 when a wave is due), then end_wave. A missing mob kind loses the wave too. Entities that cannot be read count as a full cap, like the crowd.
- Place for Spot (cage.rs) -> is_flat from level generator_type == minecraft:flat (Horizon can tell, no gap), is_bat_season from the computer's local date, slime_size of the tested box, lit TNT and falling blocks in the way; peaceful was already read. The three trait defaults in src/spawn_rules.rs are gone.
- spawn (spawned_mobs.rs) -> a slime or magma cube joins through host.summon with Size, Health and Rotation, because level_spawn_mob finalizes and draws another size. So finalize_spawn does not run for these two kinds, and they do not get the game's small random follow-range bonus.
- finalize_spawn (spawned_mobs.rs) -> a zombified piglin gets the grown, no-chicken group only while a cage's own spawn call runs (thread-local flag).
- block_entity_submit / client tick (cage_look.rs) -> draw the plain mob; wither skeleton and zombie villager models removed, and 'special' is no longer sent to the client.
NEW DEPENDENCY: chrono 0.4 (feature clock only) in hooks/Cargo.toml, for the local date: std has none and no Horizon method was found. It adds its per-platform packages to hooks/Cargo.lock.
TO WATCH IN PLAY (unit tests cannot show these): slime and magma cube sizes and health, grown piglins, the cap.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo CMD=test 56 passed

## Resolution

### 2026-12-28T19:57:05Z · @conductor

Soul cage in the game: plain mob shown, lost waves cost a tick, all spawn-rule readings real, slimes keep their tested size, 200-mob cap from tier 3, cage piglins always grown. Not played yet.
