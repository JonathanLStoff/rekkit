---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:missiles-entity-hooks
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-missile-flight', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2']
---

# rustbm: Missile entity glue: spawn, tick, chunks, NBT, sound

26.4.1 side: register entity 51, datawatcher slot 16, forced ENTITY ticket, 5x5 load, NBT and spawn sync (readSpawnData mirrors writeSpawnData) as in the spec (motion not saved), sounds and smoke on client. Never native or mixins. Done: make contract-check clean for missile; its level 5 and 7 scenarios pass.

Size: ~160k tokens.
Covers: missile, missile_chunk_loading
Read first: spec Missiles: entity EDaoDan, Missiles: chunk loading, Missiles: what is saved
Java: EDaoDan#a, EDaoDan#b, EDaoDan#writeSpawnData, EDaoDan#updateLoadChunk, EDaoDan#daoDanInit
Files: mods/icbm/hooks/src/glue/missile.rs

## Comments

### 2026-12-28T10:25:08Z · @hook-engineer

[hook-engineer] partial: Missile mover, pad wait, launch, fire, remove, tick and acts in glue/missile.rs and glue/movers.rs; the crate compiles; clippy -D warnings fails on 5 lints, 3 in my file; chunk loading, NBT spawn sync and client sound/smoke not done.
Files: mods/icbm/hooks/src/glue/missile.rs, mods/icbm/hooks/src/glue/movers.rs
HOOKS: entity 'icbm_missile' display (item_display of the missile item) -> movers::spawn/step via MoverData::Missile(Box<Missile>), saved through missile::save (Missile::saved + pos + aim) -> movers::tick (missile::step per mover, after the cluster's Engine pass) -> finish copies pos/rot/motion and carries Acts (Boom Plain -> level.explode, Boom Blast -> blast::start, Sound -> play_sound, Track -> TRACKED for radar, Claim -> launcher::claim, Drop -> item entity with set_stack and set_velocity, Spawn -> movers::spawn). Public to glue: wait_on_pad, launch, fire, remove, tracked (+ Tracked struct), begin (per tick clear). movers: spawn now returns Option<u32>; take_missile/put/seen added; ensure is pub(super). Pad: missile::Air::pad -> launcher::pad_at(&Game, [i32;3]) (present in launcher.rs). CHECK: cargo fmt ok; cargo clippy FAILS with 2 errors, neither in my files: launcher.rs has no `claim` (missile.rs:346 calls launcher::claim(game, cell, id)); machine.rs:133 E0502 borrow of entity.nbt. Clippy lints of my files are not reached until these compile. Not run: make check-mods, make agent-gate, the game. NOT DONE: chunk loading (ticket controller in register(r), TicketOwner for entities, 5x5 generate and 3x3 forced per tick; quarry.rs:27 and mod_chunk_tickets.rs show the pattern); NBT spawn sync and client sounds/smoke; protection bans (Air::banned returns false); missile item names are a guess (Kind::block() minus _explosives plus _missile; specials from the content json names); Seen.detonating is always false (pure Missile has no getter). UPDATE: launcher.rs now has claim and pad_at; the crate compiles. Real clippy -D warnings output: missile.rs:239 fire never used (wired when the cruise and rocket launchers call it); missile.rs:250 collapsible if in remove (fix: and_then on take_missile); missile.rs:274 needless &mut ** in edit (fix: pass missile); machine.rs:82 set_ivec3 unused and radar.rs:96 needless borrow (not mine, follow_ups).
