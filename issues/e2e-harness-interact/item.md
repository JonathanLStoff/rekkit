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

# e2e harness: interact_entity reports ok when the click hit nothing, and click_slot falls back silently to the player's inventory

scripts/e2e_probes.py: c_interact_entity looks, waits 20 ticks and clicks without looking again or checking a hit; _click_slot_real falls back to click-slot when the slot is not on screen, also in a drawn game with no menu open. The click then moves items in the player's inventory and looks like a mod bug, as in this ticket.

## Resolution

### 2026-12-29T02:22:23Z · @conductor

Done: scenarios corrected or added and played; the driver walks up to a creature and checks its aim before it clicks.
