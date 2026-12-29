---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: master stone re-activation calls onRitualBroken

TEMasterStone.activateRitual calls Rituals.onRitualBroken(ACTIVATE) for an existing ritual before replacing it; activate() skips it.
