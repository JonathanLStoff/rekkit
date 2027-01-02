---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: operator command to add, clear and read an aura node, for scenarios

The original has no way to make a node on demand and the port makes them only at chunk_load, so no scenario can get a node of known level. Contract A of both bore blocks assumes 'thaumrust_3 node add x y z level base', 'node clear x y z' and 'node level x y z'. Settle one form with the aura and wand contracts before the merge; without it nearly all bore scenarios fail.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

In the spec's Test commands section; built by lk-test-commands and o3-regen.
