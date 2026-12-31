---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-cruise
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-launcher-control', '@icbm-contracts-launchers', '@icbm-contracts-launchers-2', '@icbm-signal-disrupter']
---

# rustbm: Cruise launcher: slots, battery charge, aim, launch

Build the cruise launcher: missile slot 0 and battery slot 1, battery charge at 1% per tick, aim yaw and pitch easing, cruise missile sync and launch (tier <= 3, not too close, 8 blocks), exposed slot 0 only, insert from hand. The flight is the missiles slice. Done: make contract-check clean for cruise_launcher; levels 1, 3, 4 and 6 pass.

Size: ~190k tokens.
Covers: cruise_launcher
Read first: spec ### Launchers: cruise launcher
Java: TXiaoFaSheQi#g, TXiaoFaSheQi#setMissile, TXiaoFaSheQi#canLaunch, TXiaoFaSheQi#launch, TXiaoFaSheQi#onActivated
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs
