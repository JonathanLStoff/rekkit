---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: use of the magic hand mirror item (link, check, open the screen)

No glue handles the item's use. On a magic mirror it links (Place::to_item, 'Link established.', jar sound at pitch 2). Otherwise, if the linked mirror stands, it calls glue::blocks::hand_mirror_screen::open(host, player, stack); if it is gone, it wipes the link with the message and the zap sound; unlinked or unreachable does nothing. Also the tooltip and the glint. Every scenario that opens the hand mirror's screen (mirrors.json, magic_hand_mirror.json) depends on it.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket it-hand-mirror.
