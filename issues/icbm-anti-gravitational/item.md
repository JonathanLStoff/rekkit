---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-antigrav-rejuvenation
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-flying-block', '@icbm-explosive-registry', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Anti-gravitational and rejuvenation blasts

Pure logic: the side-15 ray field, the 2401-tick shell removal with 20 blocks a tick and gravity-0 flying blocks, the lift of entities below centre + 100 (AABB top kept at absolute 100), and the rejuvenation chunk regeneration plan (centre chunk only, populate after, failure kept silent except the log line). The chunk write is a separate host call, not in this file. Done: make contract-check MOD=rustbm OWNER=domain-builder clean for blast_anti_gravitational and blast_rejuvenation; their level 3 scenarios pass.

Size: ~150k tokens.
Covers: blast_anti_gravitational, blast_rejuvenation
Read first: spec blasts_waves: anti-gravitational blast, blasts_waves: rejuvenation blast
Java: ExPiaoFu#baoZhaQian, ExPiaoFu#doBaoZha, ExHuanYuan#doBaoZha
Files: mods/icbm/src/blasts/anti_gravitational.rs, mods/icbm/src/blasts/rejuvenation.rs

## Comments

### 2026-12-28T09:57:36Z · @domain-builder

[domain-builder] done: Anti-gravitational and rejuvenation written; contract-check clean, clippy clean, 57 tests pass. Anti-gravitational lift has no motionY < 0.4 check because Body carries no motion.
Files: mods/icbm/src/blasts/anti_gravitational.rs, mods/icbm/src/blasts/rejuvenation.rs
STATUS: partial
FILES: mods/icbm/src/blasts/anti_gravitational.rs, mods/icbm/src/blasts/rejuvenation.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: pass (57); cargo clippy -q --all-targets -- -D warnings: clean; make contract-check MOD=rustbm OWNER=domain-builder: matches its contract for domain-builder.
DEFERRED: (1) lift only while motionY < 0.4: mod.rs Body has no motion field, so every body in the box below centre+100 gets +0.15 motionY each call (marked as a shortcut in lift_bodies). (2) IForceFieldBlock skip: Cell has no force-field flag and no id for it was found in planning/mods/icbm*, so force fields are not skipped. (3) Rejuvenation writes no budget: one Act::Regenerate per call; the chunk write is the glue's and far above BLOCK_BUDGET, so it is not charged.
CORE-NEEDS: none in rekkit_core. Shared blasts/mod.rs needs Body.motion (see follow_ups).
NOTES: the count follows the Java return literally: calls 0..=2401 run (call 2400 returns Again, call 2401 does its work and returns Done), so 2402 calls where the spec says 2401 ticks; the spec and Java disagree by one call, please confirm. Rays and the shell use block centres (Shell stores Pos), not the exact ray point Java measures against; same as sonic. Coordinator: Act::Rise stops at 0.4; the shell scan stops past the farthest cell.

## Resolution

### 2026-12-28T09:57:36Z · @conductor

Anti-gravitational and rejuvenation written; contract-check clean, clippy clean, 57 tests pass. Anti-gravitational lift has no motionY < 0.4 check because Body carries no motion.
