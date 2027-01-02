---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: merge the corrected log fuel texts into thaumrust_3.features.json

planning/mods/thaumrust_3.features.json still says "burns 400 ticks as fuel" and "is not fuel"; contract-check therefore reports both logs as without a scenario. Not in my paths.

## Resolution

### 2026-12-28T23:29:31Z · @conductor

Checked 2026-12-28: features.json says 300 ticks, the wand test uses nine logs, the spec says block position.
