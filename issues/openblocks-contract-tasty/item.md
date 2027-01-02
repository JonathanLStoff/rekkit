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

# openblocks contract tasty_clay: the eating scenarios are played in creative

The harness leaves the player in creative, where today's game uses no food up, and two seconds of holding at 60 ticks a second eat three times. In survival one is used up and one brick counted. In 'tasty clay is registered and can be eaten at full hunger' put first, Paste: {"command": "gamemode survival"} (this scenario itself was not replayed so). From memory, 1.7.10 used food up in creative too; its ItemFood is not on disk, so a person may want to decide.

## Resolution

### 2026-12-30T07:39:38Z · @conductor

The scenarios are played in survival now; pass (ge1).
