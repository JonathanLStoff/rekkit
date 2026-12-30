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

# thaumrust_3: explicit piston flags of the arcane door, warded stone and wooden devices are not set

q_() (getMobilityFlag) is overridden: BlockArcaneDoor:330-332 and BlockWarded:92-94 return 2 (immovable), BlockWoodenDevice:545-547 returns 1 (breaks; bellows, ear, pressure plate, bore base, bore). No push_reaction is set in arcane_door.json, the 16 *_warded_stone.json or the 5 device files. These come from a method, not the material, so they were outside this ticket. Door and warded stone need IMMOVEABLE. For the devices first settle whether 1.4.7 pistons refuse blocks with a tile entity before they read flag 1.

## Resolution

### 2026-12-28T22:36:46Z · @conductor

Taken into the contract, or in tc3-piston-flags.
