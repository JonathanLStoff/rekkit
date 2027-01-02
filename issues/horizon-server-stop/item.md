---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: a server stop hook with a level, so the last LP changes are saved on stop

server_stopped has no level, so changes after the last overworld tick are lost on stop; a stop hook with the overworld LevelRef would close that gap.
