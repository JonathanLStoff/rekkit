---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-chemical
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-toxin-virus', '@icbm-blast-core']
---

# rustbm: Chemical and contagious poison clouds

Chemical and contagious clouds: cube of 14 (chemical) or 20 (contagious), halved to 7 or 10 for grenades, poisonEntity for each living entity, the gasleak sound, and the mutation step (pd to qk, qu to qr) with the mutant-not-spawned quirk kept and flagged. Done: level 3 scenarios pass for cube bounds and the effect durations.

Size: ~50k tokens.
Covers: blast_chemical, blast_contagious
Read first: spec blasts_basic: chemical and contagious blasts
Java: ExDuQi#doBaoZha, ExBianZhong#doBaoZha, Du#doPoisonEntity
Files: mods/icbm/src/blasts/chemical.rs, mods/icbm/src/blasts/contagious.rs

## Comments

### 2026-12-28T09:42:22Z · @domain-builder

[domain-builder] done: Chemical (ID 3) and contagious (ID 8) clouds written: shared cloud() and reach() in chemical.rs, contagious adds its effects and the pig and villager mutation. clippy clean, 3 unit tests pass. Armour protection from Poison is not modelled (no Body field).
Files: mods/icbm/src/blasts/chemical.rs, mods/icbm/src/blasts/contagious.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml -- blasts::chemical blasts::contagious -> 3 passed. CLIPPY: cargo clippy -q --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings -> exit 0. Constructors: Chemical::new(grenade: bool), Contagious::new(grenade: bool); the glue passes true for an EShouLiuDan (grenade) source. Both are one call and return Done; they read no cells, so they never Pause. Effects: rustbm:toxin, rustbm:virus, minecraft:nausea (the Java's confusion), blindness, hunger, weakness, amplifier 0. Sound rustbm:gasleak (in content sounds.json) at centre + 0.5, volume 4.0, pitch as condensed. Contagious then Discards each pig and villager in the cube, no Spawn: the mutant is never placed (kept quirk, flagged in spec). DEFERRED: the Poison armour rule (a player in a full anti-poison suit is not poisoned): Body has no protection field and Act has no way to say it, so the glue has to skip such players or Body needs a field. CHECKS NOT RUN: make contract-check (not requested by this run's brief beyond the list; run by the conductor). CORE-NEEDS: none. Coordinator: the full anti-poison suit is Atomic Science armour, which this mod does not have. The mutation now swaps the mob for its mutant (the original deleted it). Coordinator: reviewed and corrected (per-level tick, unload, saving, reload, item damage, lighting explosives); clippy clean, 21 blast tests pass; not run in game.

### 2026-12-28T09:42:23Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).
