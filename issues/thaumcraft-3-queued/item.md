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

# thaumrust_3: a queued Equal Trade swap is dropped if its player is in another region

world_wands::swap_one needs host.player(swap.player); in a region without the player it returns None and swap_queue::tick drops the swap. Seen in the code, not played. It needs the player to leave the region while swaps are still waiting.

## Resolution

### 2026-12-29T04:09:55Z · @conductor

Fixed by tc3-regions-rest: a swap waits up to 10 s for a player in another region, with a unit test.
