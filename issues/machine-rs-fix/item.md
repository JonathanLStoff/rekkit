---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# machine.rs: fix E0502 in Intake::inject (glue/machine.rs:133)

joules(&entity.nbt) is read while entity.nbt is borrowed mutably. The crate does not compile until it is fixed. Owned by the radar worker.
