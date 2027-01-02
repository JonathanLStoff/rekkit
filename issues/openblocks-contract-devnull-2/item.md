---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract devnull: two attributes have no scenario

contract-check: 'insert only at nesting depth below 7; depth above 5 gives the stack achievement' and 'renderer draws the held stack; recursion stops at depth 5 with the overload icon'. Scenarios that passed for both are in target/fleet/scratch/zz3.py (it writes them as JSON): 'zzdev six fit into each other and give the achievement', 'zzdev a seventh does not go in', 'zzdev four deep is no achievement', 'zzdev icons in a chest'.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

Four scenarios added for the two attributes; all pass (ge5).
