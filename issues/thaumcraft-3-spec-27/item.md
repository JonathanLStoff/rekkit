---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: a press on finished notes loses nothing from the screen

'Table and Research Table block entities' says items are still lost, but GuiResearchTable:350-361 refuses the button when the notes' damage is 64 or more; only a direct startResearch call would lose them. Contract B expects no loss.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
