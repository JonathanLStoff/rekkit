---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# outline: the store holds the armour too

death.md and the statements say 36 main stacks and 'armour is never stored'. PlayerInventoryStore.java:81-82 stores player.field_71071_by whole and line 122 takes all its slots, armour included. The port stores 41 slots.

## Resolution

### 2026-12-31T14:25:26Z · @conductor

Done: planning/mods/openblocks.parts/death.md line 176 says that the store files hold the armour too, from PlayerInventoryStore 77-88 and 121-130.
