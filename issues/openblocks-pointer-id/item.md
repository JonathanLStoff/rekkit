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

# openblocks: pointer id clashes with rustpower_2's pointer

contract-check reports openblocks:pointer as already ported by rustpower_2. Conductor to decide: rename one id, or mark the entry shared_with / not_shared with a reason. The writer did not read rustpower_2's pointer, so no reason was written into the contract.

## Resolution

### 2026-12-30T01:07:02Z · @conductor

Decided: not shared; RedPower's pointer is a crafting part, this one aims a cannon. In the contract's not_shared.
