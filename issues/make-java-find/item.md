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

# make java-find fails on text with an open bracket

TEXT='createInfusionWorkbench(' ends in a Python re.PatternError: the text is used as a pattern when it holds a special character.

## Resolution

### 2026-12-29T00:50:22Z · @conductor

Text that is not a valid pattern is now searched as it stands.
