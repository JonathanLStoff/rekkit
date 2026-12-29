---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: check the Java for a ritual started with no crystal

TEMasterStone#activateRitual is not read for this. The framework passes 0 for no crystal, so tier-1 rituals refuse. If the Java allows no crystal, the activate rule is wrong.
