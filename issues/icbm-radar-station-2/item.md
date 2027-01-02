---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-radar-block
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-radar-station', '@icbm-contracts-radar', '@icbm-contracts-radar-2', '@icbm-multiblock-filler', '@icbm-base-joule']
---

# rustbm: Radar station: redstone, placement, NBT, activation

Add the radar's redstone (emit away from the nearest threat, or all sides in emit-all mode), the 3x3 fake-cell layer placed on create and cleared on break, the wrench toggle and GUI 3 on right-click, and NBT for safety, alarm and emitAll. Done: contract-check clean for radar_station; its level 3, 5 and 6 scenarios pass.

Size: ~120k tokens.
Covers: radar_station
Read first: spec radar_emp: radar redstone (isPoweringTo / isIndirectlyPoweringTo), radar_emp: radar block placement and removal, radar_emp: radar activation, radar_emp: radar NBT
Java: TLeiDaTai#isPoweringTo, TLeiDaTai#onCreate, TLeiDaTai#onDestroy, TLeiDaTai#onActivated
Files: mods/icbm/src/radar.rs, mods/icbm/hooks/src/glue/radar.rs
