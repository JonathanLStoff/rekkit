---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: onRitualBroken hook on the Ritual trait

The original calls onRitualBroken with ACTIVATE, BREAK_STONE, REDSTONE and BREAK_MRS. The trait has no such hook yet, so a ritual that must act on a break cannot.
