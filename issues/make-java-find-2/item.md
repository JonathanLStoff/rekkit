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

# make java-find crashes on text with an open bracket

TEXT='boolean b(yc' raises re.PatternError instead of searching for the text.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
