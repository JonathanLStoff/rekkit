---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-thermobaric-ender
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-explosive-registry', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Thermobaric and ender blasts

Pure logic per tick: 7938 ray directions, 801 rays marched per tick with the 2.25 power loss and the dataList2 record (kept as the Java's inclusive boundary), the air and destroy pass in baoZhaHou; the ender pull, the 4-block dimension change, the 161-tick duration and the 20 endermen at the end. Done: make contract-check MOD=rustbm OWNER=domain-builder clean for blast_thermobaric and blast_ender; their level 3 scenarios pass.

Size: ~150k tokens.
Covers: blast_thermobaric, blast_ender
Read first: spec blasts_waves: thermobaric blast, blasts_waves: ender blast
Java: ExWenYa#baoZhaQian, ExWenYa#doBaoZha, ExWenYa#baoZhaHou, ExWan#baoZhaQian, ExWan#doBaoZha, ExWan#baoZhaHou
Files: mods/icbm/src/blasts/thermobaric.rs, mods/icbm/src/blasts/ender.rs

## Comments

### 2026-12-28T09:42:30Z · @domain-builder

[domain-builder] done: thermobaric (7938 rays marched 800 per call, reached blocks swept at the last call, damage and sound at end) and ender (power-5 explosion, pull and 4-block ToEnd for 161 calls, 20 endermen at end) written; the client-only particles (L4) are not done.
Files: mods/icbm/src/blasts/thermobaric.rs, mods/icbm/src/blasts/ender.rs
STATUS: partial
FILES: mods/icbm/src/blasts/thermobaric.rs, mods/icbm/src/blasts/ender.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml (blasts::thermobaric, blasts::ender, blasts::sonic, blasts::hypersonic): 7 passed; cargo clippy -q --all-targets -- -D warnings: clean; make contract-check MOD=rustbm OWNER=domain-builder: rustbm matches its contract for domain-builder.
DEFERRED: (1) L4 client-only particles not done: thermobaric's expanding ring of hugeexplosion and smoke, ender's portal particles on the shell. Level 4 is outside this ticket. (2) Act::Sound has no repeat flag, so ender's 'portal.portal' is played without the Java's not-repeated flag. (3) The thermobaric air-and-destroy pass runs in step at call 40 (budgeted, Pause), not in baoZhaHou: end() cannot pause, so the damage and the sound stay in end(), after the sweep, the same order as Java.
NOTE: thermobaric dedupes reached blocks by block position; Java dedupes by exact ray point. Both give the same result at the end, since the second entry of a block is air by then.
NOTE: ender pulls every body in the box, so bodies passed in by the glue must not include the explosive's own entity (the Java's entity != explosionSource check). The glue must leave it out.
NOTE: the Java still does the call-161 work of ender (pull, teleport, sound) if the caller makes that call; the port follows the spec's 161 ticks (calls 0..=160 work, Done at 161). Same note as sonic.
NOTE: thermobaric's rays and the ender pull use Shell-free marching in this file, since the cube shell does not fit a ray to 20 blocks. Coordinator: reviewed and corrected (per-level tick, unload, saving, reload, item damage, lighting explosives); clippy clean, 21 blast tests pass; not run in game.

## Resolution

### 2026-12-28T09:42:30Z · @conductor

thermobaric (7938 rays marched 800 per call, reached blocks swept at the last call, damage and sound at end) and ender (power-5 explosion, pull and 4-block ToEnd for 161 calls, 20 endermen at end) wri
