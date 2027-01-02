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

# target: the other writer's contract file (openblocks.contract/target.json) has a scenario-free attribute 'a target hit powers a neighbouring redstone lamp for its 10 ticks' and a placeholder scenario set

make contract-check MOD=openblocks reports that file's L4 attribute with no scenario and five placeholder scenarios (no expect that the block's behaviour can change). The owner of that file must fix it; I did not open that folder.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

Belongs to the other writer's file; the settle round compares both. Writers are told not to comment on each other's files.
