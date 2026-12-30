---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: menu file for the hand mirror screen

mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/magic_hand_mirror.json does not exist and is not domain-builder's to add. Its content must be {"slots": 1}. Without it hand_mirror_screen::open logs 'no menu thaumrust_3:magic_hand_mirror' and no screen opens.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket it-hand-mirror.
