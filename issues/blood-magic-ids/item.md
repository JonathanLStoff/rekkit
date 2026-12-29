---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: ids and item names (incense, divination sigil) are guesses

Scenarios use blood_magic:incense, blood_magic:divination_sigil and snake_case ids for the registry names; the items file of the slice (blood_magic.features.json items) has to confirm them before the scenarios can pass.
