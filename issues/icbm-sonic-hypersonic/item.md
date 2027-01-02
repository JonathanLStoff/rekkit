---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-sonic-hypersonic
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-flying-block', '@icbm-explosive-registry', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Sonic and hypersonic blasts

Pure logic per tick: the ray field (cube sides 8 and 12, powers 40 and 70, resistance rules), the hypersonic clear of glass and resistance above 70 in a 48-cube spread over calls under a per-tick block budget, the shell removal and detonation of explosive blocks, flying block spawn, entity push with the missile break, and the callCount end rules (8 and 12). Done: make contract-check MOD=rustbm OWNER=domain-builder clean for blast_sonic and blast_hypersonic; their level 3 scenarios pass.

Size: ~150k tokens.
Covers: blast_sonic, blast_hypersonic
Read first: spec blasts_waves: sonic blast, blasts_waves: hypersonic blast
Java: ExShengBuo#baoZhaQian, ExShengBuo#doBaoZha, ExChaoShengBuo#baoZhaQian, ExChaoShengBuo#doBaoZha
Files: mods/icbm/src/blasts/sonic.rs, mods/icbm/src/blasts/hypersonic.rs

## Comments

### 2026-12-28T09:42:29Z · @domain-builder

[domain-builder] done: sonic and hypersonic blasts written on one shared Wave (sonic.rs); rays, shell breaks, lifts, sound, entity push and the call rules done; explosive detonation and force-field skip not done (Cell carries no kind or force-field flag).
Files: mods/icbm/src/blasts/sonic.rs, mods/icbm/src/blasts/hypersonic.rs
STATUS: partial
FILES: mods/icbm/src/blasts/sonic.rs, mods/icbm/src/blasts/hypersonic.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml (blasts::sonic, blasts::hypersonic): 3 passed; cargo clippy -q --all-targets -- -D warnings: clean; make contract-check MOD=rustbm OWNER=domain-builder: rustbm matches its contract for domain-builder.
DEFERRED: (1) explosive blocks in the shell are set to air, not detonated (BZhaDan.yinZha). Cell has no explosive kind (haoMa) and Act::Next needs a What, so this needs the kind on Cell. (2) IForceFieldBlock is not skipped: no force-field id is known in mods/icbm. (3) Flying block of an explosive after its detonation: not spawned (depends on 1). (4) Glass in the hypersonic clear is matched by the id suffix 'glass' / 'glass_pane' (Java uses Material.glass); the id compare runs per cell.
CORE-NEEDS: Cell needs a glass flag, an explosive kind for explosive blocks, and a force-field flag.
NOTE: distances use the block centre (pos + 0.5), not the exact ray point. The Java ray point is a double, so the r-3..r window can differ by one block at its edge.
NOTE: the spec counts 9 waves (calls 0..=8). The Java return rule (!(callCount > 8)) would also run call 9's work if the caller makes that call; the port runs calls 0..=radius and returns Done at radius + 1, as the spec says. Coordinator: reviewed and corrected (per-level tick, unload, saving, reload, item damage, lighting explosives); clippy clean, 21 blast tests pass; not run in game.

## Resolution

### 2026-12-28T09:42:29Z · @conductor

sonic and hypersonic blasts written on one shared Wave (sonic.rs); rays, shell breaks, lifts, sound, entity push and the call rules done; explosive detonation and force-field skip not done (Cell carri
