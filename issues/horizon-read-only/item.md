---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# horizon: read-only fluid tank read for View::tank (the tank handle's resource read takes &mut Server

horizon: read-only fluid tank read for View::tank (the tank handle's resource read takes &mut ServerHost; View::tank has &self). Needs a public read of tank contents and capacity for a block position.
