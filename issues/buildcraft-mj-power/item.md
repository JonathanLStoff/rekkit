---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-power-provider
- mod:buildrust
- role:domain-builder
- step:3
- ticket
closed: 2026-12-24
closed_by: claude
---

# buildrust: MJ power provider: buffer, activation, loss

Pure Rust model of the MJ buffer: stored, capacity, min_in, max_in, receive, update, activation energy, loss of 1 per 100 ticks, useEnergy. The buffer implements the existing MjReceiver trait in crates/rekkit_hooks/src/power.rs; do not define a trait here. Done: its scenarios for mj_power pass at L3 and L4.

Size: ~60k tokens.
Covers: mj_power
Read first: spec 2.1 Energy System: Minecraft Joules (MJ)
Java: TileEngine#initialize
Files: mods/buildrust/src/power/mod.rs, mods/buildrust/src/power/provider.rs
