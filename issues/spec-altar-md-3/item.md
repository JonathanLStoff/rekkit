---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# spec altar.md: cooldown setter and where the cooldown is set after a craft are unknown

requestPauseAfterCrafting's body was not read, and the per-tick method does not set cooldownAfterCrafting on completion. Read the setter's callers and body (for example with make java-show) and state the value and the trigger in the spec.
