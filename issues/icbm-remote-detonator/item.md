---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-detonators
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-contracts-radar', '@icbm-contracts-radar-2', '@icbm-explosive-registry', '@icbm-blast-core', '@icbm-explosive-minecart']
---

# rustbm: Remote detonator and defuser

Add the remote detonator (sneak-lock 1500 J on yaSuo or tuPuo, fire 1500 J) and the defuser (2000 J per use, drops the explosive item, removes the entity, cuts a cart fuse) in src/explosive.rs. Done: contract-check clean for remote_detonator and defuser; their level 2 and 4 scenarios pass.

Size: ~110k tokens.
Covers: remote_detonator, defuser
Read first: spec radar_emp: remote detonator, radar_emp: defuser
Java: ItYaoKong#a, ItYaoKong#nengZha, ItJieJa#onLeftClickEntity
Files: mods/icbm/src/explosive.rs
