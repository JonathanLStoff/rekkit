---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-power
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@buildcraft-pipe-connection']
closed: 2026-12-24
---

# buildrust: Power pipes: per-side store, loss, overheat

Pure Rust power pipe: six per-side stores; receive stores val*(1-resistance) when pipe loss is on (default resistance 0.05, gold 0.005); a side reaching 10000 MJ explodes; each tick a side with no request loses 1 MJ; requests are summed per side and energy moves to the neighbours that asked (read the update of PipeTransportPower for the exact split, not read yet). Wood: configure(50,2,1000,1,1000), perdition(1,100), overheat counter of 100 ticks, above 40 MJ leaks at 1/40 of stored to neighbours. Implement the rekkit_hooks MjReceiver trait for the store (stored, capacity, min_in, max_in; receive), do not define a new one. Done: contract-check OWNER=domain-builder-pro clean for the three power pipes; their level 3 scenarios pass.

Size: ~150k tokens.
Covers: pipe_power_wood, pipe_power_stone, pipe_power_gold, pipe_power
Read first: spec 2.1 Energy System, 2.2 Pipe Network Mechanics
Java: PipeTransportPower:187-213, PipeTransportPower:170-185, PipeTransportPower:150-160, PipePowerWood:14-86, PipePowerGold:10-11
Files: mods/buildrust/src/transport/power.rs, mods/buildrust/src/transport/power_wood.rs

## Comments

### 2026-12-24T22:18:51Z · @domain-builder-pro

[domain-builder-pro] partial: Pure power pipe (six per-side stores, resistance, split, requests, explosion) and the wooden pipe (store, perdition, overheat, draw); clippy clean. MjReceiver not implemented: rekkit_hooks is not a dependency of the buildrust crate.
Files: mods/buildrust/src/transport/power.rs, mods/buildrust/src/transport/power_wood.rs
TEST: cargo fmt --manifest-path mods/buildrust/Cargo.toml (pass); cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings (pass, exit 0). No tests written or run, per the user's instruction. API: PowerPipe::new(material, now), receive(now, side, mj) -> bool (true at 10000), request(now, side, mj), tick(now, &impl Around) -> Vec of Action (ToPipe, ToMachine, Request, Explode); trait Around { pipe(side), receiver(side) -> Option of Receiver { ask, takes } }; WoodPipe::new(now), tick(now, around), takes(), push_for(stored). Methods take the game time because step() is lazy in the Java (it runs on the first call of a new game time). Numbers: usePipeLoss true (DefaultProps.USE_PIPELOSS = true); gold resistance 0.005 (PipePowerGold ctor, buildrust dir); default resistance 0.05 from the ticket, NOT confirmed (the transport field could not be read with java-show); explosion 10000 (receiveEnergy); overload 7500 (updateEntity); bars min 100; step: an unrequested side loses 1 MJ per tick (step); wood store configure(50,2,1000,1,1000) as config pipe_power_wood, perdition 1 per 100 ticks (configurePowerPerdition(1,100)); overheat limit 100 (MAX_OVERHEAT_TICKS); overheat counter up while full, down otherwise; push per side: above 40 a 40th plus 4, above 10 a 10th, else 1 (PipePowerWood updateEntity). Glue must: call tick once per server game tick for each pipe; for ToPipe call the neighbour's receive(now, side.opposite(), mj) and for Request its request(now, side.opposite(), mj); for ToMachine deliver to the receiver's store; on Explode or when receive returns true, remove the pipe and explode at 3.0. Java deviations: none known in the arithmetic; the wood store's perdition is applied in WoodPipe::tick because Pipe.updateEntity does not call the provider update (the framework call site is not confirmed). DEFERRED: MjReceiver for the wood store (rekkit_hooks::power::MjReceiver needs ServerHost and MjStore; the buildrust crate has no rekkit_hooks dependency and Cargo.toml is not mine). PipePowerWood#requestsPower is not a member of the decompiled class, so nothing was ported for it. CORE-NEEDS: none.
