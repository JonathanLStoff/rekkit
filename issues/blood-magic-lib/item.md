---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: lib.rs must call altar::stopped() when the server stops

MULTS is only cleared by altar::stopped(); without the call, multipliers carry across worlds.
