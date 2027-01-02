---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_big-exothermic
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-blast-entity', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Exothermic blast and conflagration stage

Shell pull with 2/3 chance, lifted blocks ordered once (dupe fixed), focus rule by day and sky, conflagration stage with fire, lava and netherrack. Done: level 3 scenarios for blast_exothermic and blast_conflagration pass.

Size: ~180k tokens.
Covers: blast_exothermic, blast_conflagration
Read first: spec blasts_big: exothermic blast, blasts_big: conflagration stage (ExTaiYang2, kind conflagration, id 28, tier 3)
Java: ExTaiYang#doBaoZha, ExTaiYang#baoZhaQian, ExTaiYang#baoZhaHou, ExTaiYang#canFocusBeam, ExTaiYang2#doBaoZha, ExTaiYang2#baoZhaQian
Files: mods/icbm/src/blasts/exothermic.rs, mods/icbm/src/blasts/conflagration.rs

## Comments

### 2026-12-28T09:42:24Z · @domain-builder-pro

[domain-builder-pro] done: Exothermic blast and conflagration stage written: shell pull with lift kick, explosion, sounds, growing ring with the set rules. Focus, light beam, push of lifted blocks and day skip are missing (no Act or Ground method), so the level 3 scenarios cannot pass yet.
Files: mods/icbm/src/blasts/exothermic.rs, mods/icbm/src/blasts/conflagration.rs
STATUS: partial. FILES: exothermic.rs (Exothermic, Pull shared with endothermic, LAST_CALL, focused stub, kick, visit), conflagration.rs (Conflagration, Ring shared with frost, Changes, stage_cost, ignite rule). TEST: cargo clippy -q --all-targets -D warnings exit 0; cargo test -q mods/icbm exit 0, 52 passed, 0 failed (includes 2 Pull tests in exothermic.rs and 1 ignite test in conflagration.rs). DEFERRED: (1) canFocusBeam (world time mod 23999 below 12000, open sky above centre, not raining): Ground has no such test, so focused() is a stub returning false, so no pull and no conflagration spawn happen. (2) Light beam EGuang (life 400, red 0.7, green 0.3, blue 0) in start and set dead in end: no Act for it. (3) Motion pass on lifted blocks in later calls and the sideways push in end: Act::Lift gives no id and Act::Push takes only a body id, so each lifted block gets its first kick only. (4) gengXin day skip (+150 to world time while time mod 23999 below 18000): needs world time; every_tick is not implemented. CORE-NEEDS: none in rekkit_core. Decisions: Java sets the ring radius to callCount, so the ring at call k covers distances in [k-2, k] (the spec text says R); body runs calls 0 to 36 and returns Done at 36 as the Java returns false there; createNetherrack taken as true (the spec gives no value); lift gravity 0.045 copied from sonic.rs (its const is private). Reload: start does not run again, so Ring.run casts the rays in step when they are missing; no hurt_bodies here (these blasts do not damage bodies in the Java). Coordinator: Ground has day_time and open_sky, flying blocks are bodies (Class::Flying), Act::Beam added, stages in blast_of; the potion is rustbm:frost_bite. 55 tests pass, clippy clean. Drawing the beam is icbm-light-beam.

## Resolution

### 2026-12-28T09:42:24Z · @conductor

Exothermic blast and conflagration stage written: shell pull with lift kick, explosion, sounds, growing ring with the set rules. Focus, light beam, push of lifted blocks and day skip are missing (no A
