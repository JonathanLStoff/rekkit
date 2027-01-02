---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: read the config file at start

hooks/src/lib.rs has an empty register and nothing calls glue::config::current, so thaumrust_3.cfg is never read or written in the game. Call it from the earliest server and client hook that has a Host (config_files is WorldOnly).

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
