---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: thermal-foundation-3
---

# Token guard refuses the report that the stop hook requires

Past 500k tokens, the guard blocks writes to target/fleet/inbox and target/fleet/progress, so the session can neither report nor stop cleanly.
