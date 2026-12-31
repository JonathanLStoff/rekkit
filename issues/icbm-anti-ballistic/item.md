---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:missiles-specials
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-missile-flight', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2']
---

# rustbm: Anti-ballistic, cluster, nuclear cluster and homing rules (src/missile.rs)

Add the four special kinds to missile.rs: lock and steer, child spawning with the 12 and 4 caps and the silent removal, tracker targeting, 6.0 blasts. Done: make contract-check clean for the four; their level 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: anti_ballistic_missile, cluster_missile, nuclear_cluster_missile, homing_missile
Read first: spec Missiles: anti-ballistic, Missiles: cluster, Missiles: nuclear cluster, Missiles: homing
Java: DFanDan#onTickFlight, DFenZhiDan#onTickFlight, DZhuiZhong#onTickFlight, DZhuiZhong#onInteract
Files: mods/icbm/src/missile.rs
