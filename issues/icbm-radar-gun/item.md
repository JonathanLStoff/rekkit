---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-hand-radar
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-radar-station-2', '@icbm-radar-screen', '@icbm-contracts-radar', '@icbm-contracts-radar-2']
---

# rustbm: Radar gun and tracker: scan, aim, needle

Build the radar gun (1000 J scan threshold, 1000-block range, saved coordinate and launcher targeting) and the tracker (0.05 J per tick drain while held, left-click tracking, session-id target, needle icon with spring damping) in src/radar.rs and the hooks glue. Done: contract-check clean for radar_gun and tracker; their level 2, 3 and 5 scenarios pass.

Size: ~150k tokens.
Covers: radar_gun, tracker
Read first: spec radar_emp: radar gun, radar_emp: tracker
Java: ItLeiDaQiang#a, ItLeiDaQiang#getSavedCoord, ItGenZongQi#a, ItGenZongQi#onLeftClickEntity, FXGenZhongQi#a, FXGenZhongQi#setup
Files: mods/icbm/src/radar.rs, mods/icbm/hooks/src/glue/radar.rs
