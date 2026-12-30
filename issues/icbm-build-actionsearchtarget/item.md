---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: build ActionSearchTarget and ActionKillTarget on top of the queue

The target finder and the kill task are in the spec but outside this ticket; the patrol runs only while no target is set, so the target logic must plug into Queue.
