---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-emp-tower
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-contracts-radar', '@icbm-contracts-radar-2', '@icbm-hooks-glue-2', '@icbm-base-joule']
---

# rustbm: EMP tower: charge, mode, discharge

Build the EMP tower in src/emp.rs and its hooks glue: max = max(2000000 * radius/150, 1000000) J at 240 V, the hum and rotation rule, discharge only when full on a rising redstone edge (mode 0 both, 1 signal, 2 wave), joules then set to 0, and NBT for banJing and muoShi. Done: contract-check clean for emp_tower; its level 3, 5 and 7 scenarios pass.

Size: ~130k tokens.
Covers: emp_tower
Read first: spec radar_emp: EMP tower
Java: TDianCiQi#g, TDianCiQi#onPowerOn, TDianCiQi#getMaxJoules, TDianCiQi#onActivated, TDianCiQi#a, TDianCiQi#handlePacketData
Files: mods/icbm/src/emp.rs, mods/icbm/hooks/src/glue/emp.rs

## Comments

### 2026-12-28T10:32:57Z · @hook-engineer

[hook-engineer] partial: EMP tower rules and block glue written; discharge starts the EMP blasts on a rising redstone edge while full. Clippy clean for mods/icbm; hooks clippy blocked by errors in other workers' files.
Files: mods/icbm/src/emp.rs, mods/icbm/hooks/src/glue/emp.rs
HOOKS: block entity emp_tower (rustbm:emp_tower) -> register() -> block_entity_part Tower: block_entity_ticks, block_entity (empty Compound), block_entity_tick -> tick: on a rising native_neighbor_signal edge while joules >= capacity(radius), blast::start EmpSignal (mode 0/1) and EmpWave (mode 0/2) at the block centre, then joules = 0; machine::joins with capacity(150) = 2,000,000 J. Saved keys: joules, radius (default 60 when absent), mode (default 0), powered (edge memory, Byte). Pure rules: capacity(radius) = max(2e6*r/150, 1e6), full(), blasts(mode). CHECK: cargo fmt done for both manifests. make check-mods MOD=rustbm not run. cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings: clean (no output). cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -- -D warnings: fails only in src/glue/launcher.rs:280 (E0308) and src/glue/missile.rs:249, not in glue/emp.rs. Java: ExDianCiWave.java:46 onDisable(400) (EMP disable length is 400 ticks, machine.rs DRAIN_TICKS = 200 is wrong; not edited, machine.rs is not mine). NOT DONE: no upper filler cell (spec says single block, onCreate not overridden; coordinator asked for set_home/clear_built and an upper cell: not used, needs a decision); no built flag; no screen or right-click GUI (icbm-emp-screen); no hum sound and no spin rotation rendering; no discharge radius from banJing (blasts/emp.rs:7 const RADIUS = 50 is fixed); intake capacity is 2,000,000 J whatever the radius (machine::joins takes one fixed capacity); no unit tests (user's rule: no tests unless asked).
