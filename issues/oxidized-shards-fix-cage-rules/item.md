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
- role:domain-builder
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: parity corrections in pure Rust

Corrections from the parity check, in pure Rust. Spec: sections "Soul cage block entity", "Soul cage spawn rules", "Soul forge block entity" (all corrected today).

1. src/cage.rs, `Cage::tick`: a wave lost because no player is near (tiers 1 and 2) or the crowd is full does not count its tick, so the next wave comes delay + 1 ticks later (`TESoulCage#g` 68-70 and 90-93 return before `count++`). A wave stopped by the signal, or whose place is bad, counts its tick. The crowd is known only to the caller: give it a way to say so. Same for the entity cap: put the cap (200 cage-made mobs within 128 blocks, tier 3 and up) here as constants with the rule. Remove the comment "the port's one change" and correct the test that locks it in.
2. src/forge.rs: when the fuel ends in the tick that finishes a smelt, the front does not go dark in that tick (`TESoulForge#g` 123-124). The next tick relights it with new fuel and something to cook, else it goes dark then.
3. src/spawn_rules.rs: ocelot needs room (liquid counts too); slime on peaceful only size 1, on a superflat world only 1 try in 4; bat from 20 October to 3 November without the 1 in 2 and with nextInt(7). Whether it is peaceful, flat or that season comes in through `Place` (say what each reading gives). A slime's or magma cube's tested size must be readable by the caller, because the mob that spawns keeps it.
4. src/shard.rs: `SPAWNER_SOULS` is a second copy of the setting's default, and the typed branch of `tooltip` and `mob_name` are never called by the hooks. Keep one default, remove what the game never runs, with its tests.

Files: mods/oxidized_shards/src/{cage,forge,spawn_rules,shard}.rs. The hooks crate must still compile: where a signature must change, keep the old call working or change only that call and say so in the report.
Done when: make agent-gate MOD=oxidized_shards passes. Playing it is step 8, that does not make this ticket partial.

## Comments

### 2026-12-28T19:41:21Z · @domain-builder

[domain-builder] done: All four corrections are in the pure crate and agent-gate passes. The hooks crate could NOT be compiled here (horizon/ is not checked out in this worktree), and the crowd tick, entity cap, slime size, flat world and bat season have no effect in the game until the hooks call them.
Files: mods/oxidized_shards/src/cage.rs, mods/oxidized_shards/src/forge.rs, mods/oxidized_shards/src/spawn_rules.rs, mods/oxidized_shards/src/shard.rs, mods/oxidized_shards/hooks/src/shard.rs
STATUS: done
TEST: cargo test (64 passed), clippy --all-targets -D warnings, contract-check OWNER=domain-builder, agent-gate MOD=oxidized_shards: all pass. NOT VERIFIED: `cargo test --manifest-path mods/oxidized_shards/hooks/Cargo.toml` stops at the missing horizon/crates/horizon-mod-api/Cargo.toml, so agent-gate passing says nothing about the hooks crate. By reading only: every other domain function the hooks call keeps its signature, and the new Place methods have defaults.

HOOKS CALL CHANGED (one line): hooks/src/shard.rs `rules::tooltip(None, souls)` is now `rules::tooltip(souls)`, because the typed branch was removed.

CAGE: tick() does not count the tick of a wave lost for want of a player (tiers 1, 2). New Cage::end_wave(&Wave): a wave stopped by crowd or cap, also midway, does not count its tick. New MOB_CAP 200, CAP_RANGE 128.0, in_cap_range(cage, x, z) (a circle sideways from the cage's centre, any height), Wave::check_cap(|| count), which counts only at tier 3 and up. Signal and bad places count the tick.
FORGE: is_lit() stays true in the tick whose finished smelt ends the fuel; the next tick relights or goes dark. The hooks already set the front from is_lit() each tick, so this needs no hook change. The gauges go by fuel alone.
SPAWN RULES: ocelot needs full room; slime and bat rules as in the spec. New Place readings, with defaults that keep the old behaviour so the hooks' impl still fits: is_flat (false), is_bat_season (false), slime_size (1). New slime_size(kind, width) -> Some(1|2|4) from box_of's width, and is_bat_season(month, day).
SHARD: SPAWNER_SOULS, mob_name and the typed tooltip branch removed with their tests; the one default left is DEFAULT in hooks/src/settings.rs.

Small differences left: in TESoulCage#g the crowd is checked before the signal, so a tier 5 cage with both a signal and a full crowd loses its tick in the original; ours counts it, as the spec says. The version changes in Cargo.toml, Cargo.lock and horizon-mod.toml (0.1.8 to 0.1.9) in the working tree are not edits of mine.

DEFERRED: none in the pure crate.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T19:41:28Z · @conductor

All four corrections are in the pure crate and agent-gate passes. The hooks crate could NOT be compiled here (horizon/ is not checked out in this worktree), and the crowd tick, entity cap, slime size,
