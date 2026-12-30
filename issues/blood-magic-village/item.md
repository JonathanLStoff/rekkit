---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: a village acts for an offline owner without the protection check

acts.rs may_change falls back to block hardness when the owner is not online, so a village can grow into a protected area after its owner logs off.
