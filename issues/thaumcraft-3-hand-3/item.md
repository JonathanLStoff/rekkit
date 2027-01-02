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

# thaumrust_3: hand mirror screen must call magic_mirror_transport::send_by_hand

glue/blocks/hand_mirror_screen.rs is still empty, so the hand mirror scenarios cannot run and send_by_hand is dead code. Call send_by_hand(host, player, &mut mirror, &items): on Sent::Gone empty the slot, on Sent::Broken write the mirror back (its link is removed), on Sent::Kept leave the items to be given back on closing. The mirror's link must be stored with tc::magic_mirror::Place::to_item. Confirm there that the host's current level is the player's, as draw_vis works on the host's level.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket it-hand-mirror.
