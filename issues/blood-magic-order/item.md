---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: order of matching layouts in activate

activate takes the first registry line whose layout is valid, while Rituals#checkValidRitual iterates a map (not read). If two layouts can match together, the chosen ritual may differ from the original.
