---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-radar-logic
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-contracts-radar', '@icbm-contracts-radar-2']
---

# rustbm: Radar station: scan, missile alarm, tick

Build the radar's pure logic in src/radar.rs: 15 W per tick while powered, spin 0.05 per tick, the scan of entities, players (hidden while holding a designator), and tiles within 500 blocks, and the missile alarm (alarm 100, safety 50, strict less-than). Done: contract-check clean for radar_station; its level 3 scenarios pass.

Size: ~150k tokens.
Covers: radar_station, radar_missile_alarm
Read first: spec radar_emp: radar station, radar_emp: radar tick (g), radar_emp: radar scan (doScan), radar_emp: missile alarm (isWeiXianDaoDan)
Java: TLeiDaTai#g, TLeiDaTai#doScan, TLeiDaTai#isWeiXianDaoDan
Files: mods/icbm/src/radar.rs

## Comments

### 2026-12-28T10:25:09Z · @hook-engineer

[hook-engineer] partial: Radar station glue written (block entity, scan each powered tick, mask-driven redstone, emit-all wrench, nine fake cells on first tick); not verified by a build because another file does not compile, and the break cleanup and chunk forcing are not done.
Files: mods/icbm/hooks/src/glue/radar.rs
HOOKS: block_entity_type radar_station -> block_entity_part Scan: block_entity_tick -> tick (count_down, scan via missile::tracked + entities_in (players by living().player(), designator = player.inventory_slots holding rustbm:laser_designator) + level.block_entities in 112-block boxes; Radar::tick, joules -15 when it scanned; mask of emits() kept per dimension and position; native_update_signal_neighbors only when the mask changes); BlockPart Scan: use_item_on -> wrench toggles emitAll flag; is_signal_source -> true; block_signal -> signal 15 when the kept mask has the face; first tick places rustbm:multiblock_filler on the 9 cells above (flag 'built'). Saved flat keys: joules (machine), safetyBanJing, alarmBanJing (ints, clamped by Settings), emitAll (byte), built (byte). CAPACITY 30 J is a guess (two ticks of 15 W, like the detector). CHECK: cargo fmt ran clean. cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -- -D warnings FAILED with 6 errors, none in radar.rs: missile.rs E0425 claim in launcher (line 342), missile.rs E0425 register in missile (glue/mod.rs:31), missile.rs E0599 entity_position (line 101), missile.rs E0599 item_entity_set_stack (line 367), missile.rs E0599 entity_set_velocity (line 369), machine.rs E0502 at line 133. No radar.rs error was reported, but borrow checking of the crate did not finish, so clippy of radar.rs is unverified. make check-mods and agent-gate not run. Not done: the screen (icbm-radar-screen), the dish drawing (turning is kept in memory and not drawn), chunk forcing from initiate, break cleanup of the cells, the emit-all chat message.

### 2026-12-28T10:33:02Z · @hook-engineer

[hook-engineer] partial: Radar station glue done as the review asked: scan of players, entities and machines every 20 ticks (staggered by position), missiles every tick, forget on level unload, cells taken away on removal through machine::clear_later and machine::tick, refusal to build over other blocks, mask-only block_signal. Not verified by a build: missile.rs lints stop the crate before the check finishes.
Files: mods/icbm/hooks/src/glue/radar.rs, mods/icbm/hooks/src/glue/machine.rs, mods/icbm/hooks/src/glue/mod.rs, mods/icbm/hooks/src/lib.rs
HOOKS: block_entity_type radar_station -> block_entity_part Scan. BlockEntityPart: block_entity_tick -> tick (build the nine rustbm:multiblock_filler cells once, over air only, else do nothing; count_down; take the kept Station; scan_others every 20 ticks at phase(pos) or when none is kept, cleared when unpowered; contacts = missile::tracked every tick + kept others; Radar::tick, joules -15 when it scanned; mask kept; native_update_signal_neighbors only on change); pre_remove_side_effects -> drop_station, machine::clear_later(dimension, nine cells above). BlockPart Scan: use_item_on (wrench toggles emitAll), is_signal_source (true), block_signal (mask_at(pos), signal 15). lib.rs: level_tick_post calls glue::machine::tick; level_unload calls glue::radar::forget. machine.rs: FILLER const, CLEAR queue, clear_later, tick (sets air only where the cell is still rustbm:multiblock_filler); removed the unused set_ivec3. glue/mod.rs: machine and radar are pub(crate). Saved flat keys: joules, safetyBanJing, alarmBanJing, emitAll, built. CAPACITY 30 J is a guess. CHECK: cargo fmt ran. cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -- -D warnings: 3 errors, all in missile.rs (not owned): L239 'fire' never used, L250 collapsible if, L274 needless deref; the crate stops there, so lints in radar.rs and machine.rs are not reported (none were in the last full pass before the review). make check-mods and agent-gate not run. Known shortcuts: mask_at and drop_station match on position only (two radars at one position in two dimensions share a record); pre_remove needs a kept station to know the dimension, so a radar that never ticked leaves nothing to clear (its cells are not built either). Not done: the screen (icbm-radar-screen), the dish drawing, chunk forcing from initiate, the emit-all chat message.

### 2026-12-28T10:33:02Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
