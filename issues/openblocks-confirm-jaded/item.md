---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks: confirm that the jaded ladder needs a block behind it and cannot go on a floor or ceiling

Inherited from vanilla 1.7.10 BlockTrapDoor, whose source is not on this machine; the port has it from memory. The outline does not mention it.

## Resolution

### 2026-12-30T03:15:01Z · @conductor

Confirmed from the 1.7.10 trapdoor: never on side 0 or 1, support behind it needed, drops without it.
