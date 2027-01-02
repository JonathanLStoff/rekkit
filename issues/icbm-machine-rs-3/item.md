---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: machine.rs inject does not compile (E0502 at line 133)

mods/icbm/hooks/src/glue/machine.rs:133 calls set_joules(&mut entity.nbt, joules(&entity.nbt) + took). Read the joules into a local first. This stops the whole rustbm hooks crate from building, so every RustBM hook ticket is blocked.
