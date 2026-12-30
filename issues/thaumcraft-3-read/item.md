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

# thaumrust_3: read the config at start in hooks/src/lib.rs

Nothing calls glue::config::current, so config/thaumrust_3.cfg is not read or written in the game. Call glue::config::current(host.config_files()) from the server_starting hook and from a client start hook. lib.rs was not among this ticket's files.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
