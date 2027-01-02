---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: glue/aspect_table.rs is not declared in glue/mod.rs

The file exists but has no `pub mod aspect_table;`, so it is not compiled or tested. Its add_listener(AddServerReloadListenersEvent) also needs a line in an add_server_reload_listeners method in lib.rs once it is declared. Ignore this if its own ticket is still running.

## Resolution

### 2026-12-28T04:56:42Z · @conductor

Code written and connected in lib.rs; what is left (clippy, undeclared files, the reload listener) is one ticket: tc3-wire-loose-ends.
