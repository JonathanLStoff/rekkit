---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: ModContainer needs a per-slot stack limit (getInventoryStackLimit)

The plinth and pedestal hold 1 item; can_place_item stops a second insert, but one bulk insert into the empty slot can still put in more than 1.
