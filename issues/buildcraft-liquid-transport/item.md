---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-liquids
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@buildcraft-pipe-connection']
closed: 2026-12-24
---

# buildrust: Liquid transport and liquid pipe kinds

Pure Rust liquid flow: 250 mB per section, default flowRate 10 per tick and travelDelay 12, TTLs 60/80/30; gold flowRate 40 and travelDelay 4; wood buffers up to 1000 mB from the tank in front at 1 MJ per 1000 mB and moves up to flowRate per tick; iron routes to one output side; sandstone fills only from pipes; void destroys the fluid. The flow in PipeTransportLiquids beyond line 120 is not read by the spec: read it here. Emerald liquid: confirm against its Java before finishing. Done: contract-check OWNER=domain-builder-pro clean for the eight liquid pipes; their level 3 scenarios for flow rate pass.

Size: ~180k tokens.
Covers: pipe_liquids_wood, pipe_liquids_cobblestone, pipe_liquids_stone, pipe_liquids_iron, pipe_liquids_gold, pipe_liquids_emerald, pipe_liquids_void, pipe_liquids_sandstone, pipe_liquids
Read first: spec 2.2 Pipe Network Mechanics, 6.3 Features (subsystems)
Java: PipeTransportLiquids:20-120, PipeLiquidsWood:33-57, PipeLiquidsWood:70-90, PipeLiquidsSandstone:27-35, PipeLiquidsVoid:26-28, PipeLiquidsGold:9-13
Files: mods/buildrust/src/transport/liquid.rs, mods/buildrust/src/transport/liquid_kinds.rs

## Comments

### 2026-12-24T22:25:38Z · @domain-builder-pro

[domain-builder-pro] partial: Liquid pipe state and flow (settle, push out, centre share and gather, wood/emerald pull) plus the per-kind rates, the void and sandstone rules are written; clippy -D warnings is clean. The block glue, the eight contract checks and the flow-rate scenarios are not done.
Files: mods/buildrust/src/transport/liquid.rs, mods/buildrust/src/transport/liquid_kinds.rs
STATUS: partial. FILES: liquid.rs, liquid_kinds.rs (only). TEST: cargo fmt --manifest-path mods/buildrust/Cargo.toml exit 0; cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings exit 0. No tests written or run. DEFERRED: (1) the glue in the pipe block: build a Setup from the block, implement Around (joined, open, room, stock) from the neighbours, apply Action::Push (neighbour fill with the same amount) and Action::Drain (tank drain), call charge before tick; not in my two files. (2) contract-check OWNER=domain-builder-pro for the eight liquid pipes and the level 3 flow-rate scenarios: not run, needs the glue. (3) wooden exclusion list (woodenPipe.liquid.exclusion, PipeManager.canExtractLiquids): not modelled, the glue must pass tank_in_front as false for excluded blocks. CORE-NEEDS: none. NUMBERS (Java source): flowRate 10 default (PipeTransportLiquids:28); gold 40 (PipeLiquidsGold:11); emerald 40 (PipeLiquidsEmerald:10). travelDelay 12 (PipeTransportLiquids:27); gold 4 (PipeLiquidsGold:12); emerald 4 (PipeLiquidsEmerald:11). LIQUID_IN_PIPE 250 (PipeTransportLiquids:20). INPUT_TTL 60, OUTPUT_TTL 80, OUTPUT_COOLDOWN 30 (PipeTransportLiquids:21-23). Pull: 1 MJ to 1000 mB while the buffer is at most 1000 (PipeLiquidsWood.doWork, buildrust dir). Void fill returns the amount (PipeLiquidsVoid:26-28). Sandstone fill only from a TileGenericPipe (PipeLiquidsSandstone:27-35). UNSURE: the buffer can reach 2000 mB, not 1000 as the ticket says, because the Java checks <= 1000 before it adds 1000; I followed the Java. The side order is Direction::ALL, assumed to match VALID_DIRECTIONS (not checked). The constructors of the cobblestone, stone, iron, void and sandstone pipes were not read: their default 10 and 12 are assumed. The Java order of the pull charge versus the transport tick is not checked; I charge first. Power::spend(1.0, 1.0) is assumed to work as in extract.rs, and a fraction of 1 MJ is lost. The fill signature is fill(setup, side, fluid, amount) instead of fill(side, fluid, amount), because the sandstone and void rules and the wood pull need the material and the facing, which the state does not hold (Material and Direction have no serde).
