---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# harness: `screen` hangs 60 s with a container open in a run without --drawn, and the rest is not played

Seen in runs g1, d1 and e1, each with a vanilla chest open: {'error': 'timed out after 60 s'}, then quit. No failure is printed, and the count is misleading: g1 said '19 scenarios ran', its trace holds 12 of 20. Such a scenario needs a click, key or photo step so that it is played in the drawn run.

## Resolution

### 2026-12-30T07:39:38Z · @conductor

try.py now says NOT A PASS and the numbers when scenarios were not played; the steps page says how to write such a scenario.
