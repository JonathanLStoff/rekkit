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

# thaumrust_3: remove the unused Wobbles from src/warded_jar.rs

The warded jar no longer wobbles, so tc::warded_jar::Wobbles, its test and the module's line 'click makes it wobble on a client' have no user. The file is outside this ticket's paths.

## Resolution

### 2026-12-28T21:20:34Z · @conductor

In ticket tc3-jar-weather.
