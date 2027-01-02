---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: soul-shards-3-2
---

# make hook-show does not print the Rust signature of a hook

For living_death, anvil_update, register_configs and others it prints 'fn name()' without the host and event parameter types or the return type, though the role file says to take signatures from it. The types had to be found through compiler errors (HostSide for the config hooks, &dyn Host for finalize_spawn).
