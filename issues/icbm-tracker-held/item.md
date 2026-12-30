---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: tracker held-item and chat around Missile::aim_at

aim_at only refuses a wrong state; the engine must check the held tracker item, its tracking entity and send 'Missile target locked to: <name>'.
