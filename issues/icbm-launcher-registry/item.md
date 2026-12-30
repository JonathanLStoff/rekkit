---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-registry
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-cruise-launcher', '@icbm-signal-disrupter']
---

# rustbm: Launcher registry: live launchers by area

Build the launcher registry: add, purge all dead entries in one pass (fixed desync), strict area query. Frequency lookup uses frequency.rs from the frequency ticket and does not edit it. Done: levels 3 and 5 pass for the registry.

Size: ~100k tokens.
Covers: launcher_registry
Read first: spec ### Launchers: registry
Java: FaSheQiGuanLi#naFaSheQiInArea, FaSheQiGuanLi#qingLiFaSheQi, FaSheQiGuanLi#jiaFaSheQi
Files: mods/icbm/src/launcher.rs
