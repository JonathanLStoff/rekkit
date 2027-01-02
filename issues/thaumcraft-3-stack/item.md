---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a stack on its way through a mirror may be lost if the server stops before the other level's next tick

From reading the code, not reproduced. An errand is held in memory (Removed::push) and copied to the target level's saved data only in that level's own tick (Removed::ready). A stack sent to a level that has already ticked in the server's last tick is gone from the sender's world and saved nowhere; server_stopped then clears the list. The window is at most one tick, and was there for split levels, but every stack between dimensions now goes this way. A fix needs a copy saved with the sender's level, or a last pass when the server is stopping, in removed.rs, which this ticket does not own.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Taken up in the tc3-late-* and tc3-recheck-a2/a3/b2/b3 tickets.
