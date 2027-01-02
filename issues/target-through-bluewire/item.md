---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# target: 'through bluewire' in the L4 attribute is not in the Java

BlockTarget powers neighbours through vanilla redstone (isProvidingWeakPower/StrongPower = strength on all sides). The attribute's 'bluewire' wording is wrong; the contract tests a vanilla redstone lamp. The door clause is not tested.

## Resolution

### 2026-12-30T00:42:37Z · @conductor

Same finding as openblocks-target-l4, corrected in the outline.
