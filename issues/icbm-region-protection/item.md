---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: region protection store for the Virus spread

mods/icbm/src/protection.rs has the rule but no region data reaches the hooks, so the spread treats every place as unprotected (UNPROTECTED in glue/effects.rs).
