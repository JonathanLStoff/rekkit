---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: sprites in contracts are icon names, not sheet#index paths

The contract format wants <sheet path>#<index>; the Java only gives AlchemicalWizardry:<name> icon names. The sheet index has to come from the decompiled assets, which this slice did not read.
