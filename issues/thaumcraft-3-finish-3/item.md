---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: finish thaumcraft-3-angry: compile, unit tests, clippy

The hooks crate could not be built to the end, because lib.rs calls glue::aura::commands, run_command and tick, which did not exist in glue/aura.rs. zombies.rs has had name and type checks only.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
