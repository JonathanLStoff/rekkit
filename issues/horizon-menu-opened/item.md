---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a menu opened in the same click that places its block is closed by the client and its inventory contents are lost

PlayerRef::open_menu right after set_block in on_item_use_first returns true, but the client still has the old block, finds no screen and sends ContainerClose. The slots sent with the menu seem to be counted as sent, so the held stack stays as a ghost. We work around it by opening two ticks later. Found by reading the engine; not reproduced in an engine test.
