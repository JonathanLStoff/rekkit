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

# thaumrust_3: held right-click with the Sword of the Zephyr does not wear it in the scenario

Level 2 scenario 'a 20 block fall hurts, but not with right-click held; held, it wears 1 every 20 ticks': damage stays 100 after 100 ticks held, with and without blocks_attacks. The fall half passes. Cause not found; start at blow() in hooks/src/glue/items/tools.rs, or whether the second hold in the scenario starts a use at all.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
