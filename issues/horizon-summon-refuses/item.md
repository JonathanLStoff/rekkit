---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: /summon refuses a declared general entity without a UUID

summon_with_nbt gives the record no UUID, so load_general_tree refuses it: 'general entity envelope field "UUID" is malformed', and the player reads 'Unable to summon entity'. Vanilla makes a random one. NBT keys the engine does not know (Value:50s) are also dropped and never handed to the mod.
