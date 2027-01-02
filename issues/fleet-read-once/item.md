---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# fleet: the read-once hook counts a cancelled make java-show as shown

A java-show call cancelled together with a refused parallel call gave no output, but the hook refused the repeat with 'it is still in your context above', so the method could not be read.
