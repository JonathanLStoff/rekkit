---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: angry_zombie 'comes for a survival one from 18 blocks' fails its last check

Failed in the one run it was played. The zombie did hit the player for 6 or more; the step after it, 'execute at @s if entity @e[type=thaumrust_3:angry_zombie,distance=..12]', returned an empty chat instead of 'Test passed'. Cause not found: the zombie farther than 12 or gone, or the harness missing the chat line.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
